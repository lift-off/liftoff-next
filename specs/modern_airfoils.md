# Modern airfoils

> **Kurzfassung (Deutsch):** Alle 2242 Profile der alten Version werden wieder mitgeliefert. Neuere Profile sind kaum darunter. Darum kommt die JX-Familie mit vorgerechneten Polaren dazu, weil sie frei lizenziert ist. Für alle anderen neuen Profile brauchen wir zuerst eine Erlaubnis. Marc hat am 2. Januar 2027 vier Autoren angefragt, die Antworten sind offen. Was nicht mitgeliefert werden darf, kann der Nutzer selbst importieren. Die App verlinkt dazu die Seiten der Autoren.

Status: 2 January 2027. The airfoils under [What ships today](#what-ships-today) are in the beta.

## Decided

- All airfoils of the old Liftoff ship again, in [`data/airfoils/old-liftoff`](../data/airfoils/old-liftoff/README.md). Marc decided this on 26 December 2026, because the old version has shipped them for many years without a complaint. This does not clear the rights. Each family has its own folder, so that it can be removed on request. Authors who want this can open an [issue](https://github.com/lift-off/liftoff-next/issues/new/choose) or write to liftoff@idev.ch.
- The JX family ships too, with polars already computed.
- Polars are computed with [NeuralFoil](https://pypi.org/project/NeuralFoil/) (MIT). XFOIL is GPL and is not integrated.
- The page "Airfoils" of the app, the help and the website link to airfoils that we cannot ship, with a short guide for the import (Marc, 2 January 2027). They link to the page of the source, never to a single file. See [Links to other sources](#links-to-other-sources).
- Code is Apache 2.0. Airfoil data keeps its own license.

## Proposed, not decided

- Users import airfoils we cannot ship, and the app computes the polars. The beta works this way.

## Starting point

The old Liftoff database has 2242 airfoils, with polars at up to 20 Reynolds numbers from 30,000 to 500,000. That is too low for large, fast gliders. Many classics are included (HQ, HQ/W, HN, MH, RG, SD, AG03 to AG27), but few newer ones.

## What is in demand

There are no statistics. This ranking comes from about ten sources, mostly German-language and about gliders: forum threads from 2016 to 2026, kit descriptions and a wind tunnel study. Ranks 1 and 2 are well supported, from rank 4 on it is an estimate. Powered models were not looked at. "Asked" means that Marc asked the author for permission on 2 January 2027. There is no answer yet, so none of these airfoils may ship.

| Rank | Airfoils | Used for | In the old database | Can we ship it? |
|---|---|---|---|---|
| 1 | AG35 to AG38 (Mark Drela) | RES/F3L, wooden wings | no | No license stated. Asked |
| 2 | SA7036 i, m, a (Benjamin Rodax) | Scale and large gliders | only the base SA7036 | No license found. Asked |
| 3 | HQ/W, with HQ/ACRO at the tip (Helmut Quabeck) | Scale and large gliders | HQ/W yes, HQ/ACRO no | No permission yet. Asked |
| 4 | MHSD (Philip Kolb) | Slope and aerobatic gliders | no | Coordinates published by the author in 2014, without a license. Asked |
| 5 | JX (Jochen Guenzel) | Slope, F3F/F3B, large gliders | no | Yes, CC BY-SA 4.0. Included |
| 6 | PW75, PW2019, HS130 | Flying planks | no | Not checked. JX-RS covers this use |

Also missing, without a rank: BRF3L (Benjamin Rodax, 2026) for RES/F3L. He published the coordinates and allows private use. For commercial use he wants to be contacted. Asked, together with SA7036. Others are HQ/DS, HQ/Winglet, AG31 to AG34, AG44ct and TP29 (F5J).

Main sources:

- [Wind tunnel study for the RES class](http://www.sanderbuitendijk.nl/Modelvliegen/SaBuRES-V1/Images/Windkanal_RES.pdf): calls AG35 the standard airfoil of the class
- Kits with AG35 to AG38: [RESilience](https://www.heinemann-flugmodellbau.de/p/resilience-f3l-res-segelflugmodell-bausatz), [Purito](https://holzmodellbau-schweiger.de/Purito/Purito-Segler/)
- RC-Network threads: [ASG 29 (2026)](https://www.rc-network.de/threads/asg-29-1-4-eigenbau.12081262/), [Which airfoil? (2025)](https://www.rc-network.de/threads/welches-profil.12087362/), [Tip airfoil for HQ/W (2024)](https://www.rc-network.de/threads/suche-empfehlung-f%C3%BCr-ein-au%C3%9Fenprofil-zu-hq-w-2-5-10.12035752/), [Flying planks (2024)](https://www.rc-network.de/threads/wie-flugverhalten-von-brettnurfl%C3%BCgler-stabilisieren.12028769/), [HQ laminar airfoils (2022)](https://www.rc-network.de/threads/frage-zu-hq-laminar-profilen.11904307/)
- Coordinates from the authors: [MHSD (2014)](https://www.rc-network.de/threads/neuer-mhsd-profilstrak-f%C3%BCr-mittelgro%C3%9Fe-hang-und-kunstflugsegler-pr%C3%A4sentation.477203/), [BRF3L (2026)](https://www.rc-network.de/threads/resonate-und-ein-neuer-profilstrak-f%C3%BCr-f3l.12106438/)
- Rights: [JX library](https://github.com/jxjo/Airfoils), [MH terms](https://www.mh-aerotools.de/airfoils/global_index.htm) ("personal use")

## What ships today

The 2242 airfoils of the old Liftoff, see above, and 62 JX airfoils in [`data/airfoils/jx`](../data/airfoils/jx/README.md). The README there covers license, polars and accuracy. They use the file format described in [architecture.md](architecture.md#files). [`tools/airfoils/build_jx_library.py`](../tools/airfoils/build_jx_library.py) rebuilds them if the format or the source changes.

The JX data is CC BY-SA 4.0. The app must show the author and the license.

## Links to other sources

The links are in [`airfoilsources.ts`](../src/desktop/ui/airfoilsources.ts) and in the questions and answers of the website. The import was tested with the files of these pages on 2 January 2027.

| Source | Result of the import |
|---|---|
| [Drela Airfoil Shop](https://charlesriverrc.org/articles/on-line-plans/mark-drela-designs/drela-airfoil-shop/) | AG 34 to AG 38 and the other tested `.dat` files work. The files for AG 31 to AG 33 are only placeholders there |
| [HQ airfoils, update 2023](https://www.hq-modellflug.de/hq-profile.htm) | All 319 airfoils of the ZIP archive work as `.dat`. Each one also comes as two `.koo` files, so importing a whole folder creates duplicates |
| [UIUC database](https://m-selig.ae.illinois.edu/ads/coord_database.html) | The seven tested `.dat` files work. SA7036 was not imported, because Liftoff already has an airfoil with this name |

Not linked: [MH airfoils](https://www.mh-aerotools.de/airfoils/global_index.htm). Most are already included, and the page has the coordinates only as text or XML, not as a file that Liftoff reads.

## Adding an airfoil

1. Check the license or get permission, and note it here.
2. Take the coordinates from the author's own source and leave them unchanged.
3. Compute the polars the same way as for JX.
4. Store it in its own folder with a README that names author, source and license.

## Open

- Do Mark Drela, Helmut Quabeck, Benjamin Rodax and Philip Kolb allow us to ship their airfoils? Until then, users import them.
- The rights to the old database are unclear. Only HQ, MH and AG were looked at. One part of the data comes from the older programs AEROCALC and AERODESIGN, another part was recalculated for Liftoff with the program Profili.
- Replace the old polars with our own from the wind tunnel? Then all polars would come from one known method. The classic mode would then give other results than the old Liftoff.
- Check the 38 airfoils with a damaged outline.
- No freely licensed modern airfoil was found for F5J.
- Look at powered models.
