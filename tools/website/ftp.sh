#!/usr/bin/env bash
# Steps around the upload of the landing page, for .github/workflows/deploy-landing-page.yml.
# Needs FTP_SERVER, FTP_USERNAME, FTP_PASSWORD and SITE in the environment.
set -euo pipefail

OLD_DOWNLOADS=/sites/default/files/downloads/liftoff
CURL_FOLDER_NOT_FOUND=9
CURL_FILE_NOT_FOUND=78

ftp() {
  curl --silent --show-error --ssl-reqd --connect-timeout 30 \
    --variable %FTP_USERNAME --variable %FTP_PASSWORD --expand-user '{{FTP_USERNAME}}:{{FTP_PASSWORD}}' "$@"
}

# Downloads a file. Returns 1 if it does not exist and stops on any other error.
fetch() {
  local status=0
  ftp --output "$2" "ftp://$FTP_SERVER/$1" 2>/tmp/ftp-error || status=$?
  if [ "$status" -eq "$CURL_FILE_NOT_FOUND" ] || [ "$status" -eq "$CURL_FOLDER_NOT_FOUND" ]; then return 1; fi
  if [ "$status" -ne 0 ]; then
    cat /tmp/ftp-error >&2
    exit "$status"
  fi
}

# There are other folders next to the landing page. The upload must not touch them.
check_no_foreign_files() {
  local on_server ours
  on_server=$(ftp --list-only "ftp://$FTP_SERVER/" | tr -d '\r' | sort)
  ours=$({ ls -A landing_page; echo https-test; } | grep -vxE 'index\.html|robots\.txt' | sort)
  if comm -12 <(echo "$on_server") <(echo "$ours") | grep .; then
    echo "::error::These names are already on the server and do not come from this workflow. Nothing was changed."
    exit 1
  fi
}

backup() {
  mkdir -p "$1"
  if fetch .ftp-deploy-sync-state.json /tmp/sync-state.json; then
    echo "The website already comes from this workflow, nothing to save."
    return
  fi
  if fetch .htaccess /tmp/htaccess; then
    echo "::error::There is already a .htaccess on the server. Save it and merge it with landing_page/.htaccess first."
    exit 1
  fi
  if ! fetch "${OLD_DOWNLOADS#/}/wupdate.ini" /tmp/wupdate.ini; then
    echo "::error::The FTP account does not start in the folder of idev.ch, because the old downloads are missing."
    exit 1
  fi
  check_no_foreign_files
  fetch index.html "$1/index.html" || echo "There is no index.html to save."
  echo "is_first=true" >>"${GITHUB_OUTPUT:-/dev/null}"
}

expect() {
  local status
  status=$(curl --silent --output /dev/null --head --max-time 30 --write-out '%{http_code}' "$2" || true)
  if [ "$status" != "$1" ]; then
    echo "::error::$2 answers $status instead of $1."
    return 1
  fi
  echo "$status $2"
}

# If the server does not tell the rules about HTTPS, every page would redirect to itself.
check_https() {
  local folder
  folder=$(mktemp -d)
  echo '<!doctype html><meta name="robots" content="noindex" /><title>Test</title>' >"$folder/index.html"
  ftp --ftp-create-dirs --upload-file "$folder/index.html" "ftp://$FTP_SERVER/https-test/index.html"
  ftp --upload-file landing_page/.htaccess "ftp://$FTP_SERVER/https-test/.htaccess"
  expect 200 "$SITE/https-test/"
}

check_site() {
  local is_ok=true path
  for path in / /en.html /umstieg/ "$OLD_DOWNLOADS/liftoffsetup.exe" "$OLD_DOWNLOADS/LiftOffManual.pdf" "$OLD_DOWNLOADS/wupdate.ini"; do
    expect 200 "$SITE$path" || is_ok=false
  done
  [ "$is_ok" = true ]
}

case "${1:-}" in
  backup) backup "$2" ;;
  check-https) check_https ;;
  check-site) check_site ;;
  *) echo "Usage: ftp.sh backup <folder> | check-https | check-site" >&2; exit 2 ;;
esac
