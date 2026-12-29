import OSLog
import SwiftUI
import WebKit

/// A page that the app shares with the desktop app. It comes from the app, never from the network.
@MainActor
final class WebPage: NSObject {
    enum Name: String { case airfoils, reports, comparison, help, welcome, crash, about }

    struct Content: Equatable {
        var modelName = ""
        var calculationMode = CalculationMode.modern
        /// The name of the report, the page of the help, or a `Landing`.
        var subject = ""
        var isIn3D = false
        var isBlueprint = false
        /// From `resultsForPages`, or an `AirfoilPlace`.
        var results = "{}"
    }

    static let language = Bundle.main.preferredLocalizations.first?.hasPrefix("de") == true ? "de" : "en"

    let view: WKWebView
    /// "shown" after every change, or what the user asked for in the page.
    var onMessage: (String) -> Void = { _ in }

    /// Answers a question of the page. Both are JSON.
    var onQuestion: (String) async -> String = { _ in "{}" }

    private var content: Content?
    private var isLoaded = false

    init(_ name: Name) {
        let configuration = WKWebViewConfiguration()
        configuration.setURLSchemeHandler(PageFiles(), forURLScheme: PageFiles.scheme)
        configuration.websiteDataStore = .nonPersistent()
        // On an iPad, pages would ignore the width that they ask for.
        configuration.defaultWebpagePreferences.preferredContentMode = .mobile
        view = WKWebView(frame: .zero, configuration: configuration)
        super.init()
        configuration.userContentController.add(MessageReceiver(page: self), name: "liftoff")
        configuration.userContentController.addScriptMessageHandler(QuestionReceiver(page: self), contentWorld: .page, name: "question")
        view.navigationDelegate = self
        view.isOpaque = false
        view.backgroundColor = .clear
        #if DEBUG
        view.isInspectable = true
        #endif
        view.load(URLRequest(url: URL(string: "\(PageFiles.scheme)://pages/\(name.rawValue).html")!))
    }

    func show(_ content: Content) {
        guard content != self.content else { return }
        self.content = content
        if isLoaded { render() }
    }

    /// The scripts of the page are there.
    fileprivate func start() {
        isLoaded = true
        render()
    }

    private func render() {
        guard let content else { return }
        let isSameLanguage = Locale.current.language.languageCode?.identifier == Self.language
        let options: [String: Any] = [
            "language": Self.language,
            "locale": isSameLanguage ? Locale.current.identifier(.bcp47) : Self.language,
            "isBlueprint": content.isBlueprint,
            "modelName": content.modelName,
            "calculationMode": content.calculationMode == .classic ? "classic" : "modern",
            "subject": content.subject,
            "is3d": content.isIn3D,
        ]
        Task {
            do {
                _ = try await view.callAsyncJavaScript("window.show(options, results)", arguments: ["options": options, "results": content.results], contentWorld: .page)
            } catch {
                Logger().error("A page failed: \(error)")
            }
        }
    }

    /// The page on A4 sheets. The sheets of the reports have their own margins.
    func pdf() -> Data {
        let renderer = SheetRenderer()
        renderer.addPrintFormatter(view.viewPrintFormatter(), startingAtPageAt: 0)
        let data = NSMutableData()
        UIGraphicsBeginPDFContextToData(data, renderer.paperRect, nil)
        renderer.prepare(forDrawingPages: NSRange(location: 0, length: renderer.numberOfPages))
        for page in 0..<renderer.numberOfPages {
            UIGraphicsBeginPDFPage()
            renderer.drawPage(at: page, in: renderer.paperRect)
        }
        UIGraphicsEndPDFContext()
        return data as Data
    }
}

extension WebPage: WKNavigationDelegate {
    /// The system can end the process of a page to save memory.
    func webViewWebContentProcessDidTerminate(_ webView: WKWebView) {
        isLoaded = false
        webView.reload()
    }

    func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction) async -> WKNavigationActionPolicy {
        action.request.url?.scheme == PageFiles.scheme ? .allow : .cancel
    }
}

/// The web view keeps this alive, so it must not keep the page alive.
private final class MessageReceiver: NSObject, WKScriptMessageHandler {
    weak var page: WebPage?

    init(page: WebPage) {
        self.page = page
    }

    func userContentController(_ controller: WKUserContentController, didReceive message: WKScriptMessage) {
        guard let text = message.body as? String else { return }
        if text == "ready" { page?.start() } else { page?.onMessage(text) }
    }
}

private final class QuestionReceiver: NSObject, WKScriptMessageHandlerWithReply {
    weak var page: WebPage?

    init(page: WebPage) {
        self.page = page
    }

    func userContentController(_ controller: WKUserContentController, didReceive message: WKScriptMessage) async -> (Any?, String?) {
        guard let question = message.body as? String, let page else { return (nil, "no page") }
        return (await page.onQuestion(question), nil)
    }
}

/// JavaScript modules do not load from files, so the pages have their own scheme.
private final class PageFiles: NSObject, WKURLSchemeHandler {
    static let scheme = "liftoff-page"

    private static let types = ["html": "text/html", "js": "text/javascript", "css": "text/css", "md": "text/markdown", "svg": "image/svg+xml"]

    func webView(_ webView: WKWebView, start task: any WKURLSchemeTask) {
        guard let url = task.request.url, let folder = Bundle.main.resourceURL?.appending(path: "Pages"),
            let type = Self.types[url.pathExtension], let content = try? Data(contentsOf: folder.appending(path: url.path()))
        else {
            task.didFailWithError(URLError(.fileDoesNotExist))
            return
        }
        let headers = ["Content-Type": "\(type); charset=utf-8", "Content-Length": String(content.count), "Access-Control-Allow-Origin": "*"]
        task.didReceive(HTTPURLResponse(url: url, statusCode: 200, httpVersion: nil, headerFields: headers)!)
        task.didReceive(content)
        task.didFinish()
    }

    func webView(_ webView: WKWebView, stop task: any WKURLSchemeTask) {}
}

private final class SheetRenderer: UIPrintPageRenderer {
    private static let a4 = CGRect(x: 0, y: 0, width: 210 / 25.4 * 72, height: 297 / 25.4 * 72)

    override var paperRect: CGRect { Self.a4 }
    override var printableRect: CGRect { Self.a4 }
}

struct WebPageView: UIViewRepresentable {
    let page: WebPage
    let content: WebPage.Content

    func makeUIView(context: Context) -> WKWebView { page.view }

    func updateUIView(_ view: WKWebView, context: Context) {
        var content = content
        content.isBlueprint = context.environment.colorScheme == .dark
        page.show(content)
    }
}
