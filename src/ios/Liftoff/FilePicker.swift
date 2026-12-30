import SwiftUI

/// The file dialog of the system for a page that waits for the answer.
@MainActor @Observable
final class FilePicker {
    fileprivate struct Request {
        let isFolder: Bool
        let allowsSeveral: Bool
        let answer: CheckedContinuation<[URL], Never>
    }

    fileprivate var request: Request?

    /// Empty if the user cancels.
    func pick(isFolder: Bool = false, allowsSeveral: Bool = false) async -> [URL] {
        guard request == nil else { return [] }
        return await withCheckedContinuation { request = .init(isFolder: isFolder, allowsSeveral: allowsSeveral && !isFolder, answer: $0) }
    }

    fileprivate func finish(_ urls: [URL]) {
        request?.answer.resume(returning: urls)
        request = nil
    }
}

extension View {
    func filePicker(_ picker: FilePicker) -> some View {
        fileImporter(
            isPresented: .init { picker.request != nil } set: { _ in },
            allowedContentTypes: picker.request?.isFolder == true ? [.folder] : [.data],
            allowsMultipleSelection: picker.request?.allowsSeveral == true
        ) { result in
            picker.finish((try? result.get()) ?? [])
        } onCancellation: {
            picker.finish([])
        }
    }
}

/// A question of a page for the Rust code.
struct PageQuestion {
    static let canceled = #"{"value":null}"#

    private var values: [String: Any]

    init?(_ json: String) {
        guard let values = (try? JSONSerialization.jsonObject(with: Data(json.utf8))) as? [String: Any] else { return nil }
        self.values = values
    }

    var command: String? { self["command"] }

    subscript<Value>(name: String) -> Value? { values[name] as? Value }

    /// The Rust code reads the files itself.
    func json(with files: [URL]) -> String {
        var values = values
        values["paths"] = files.map { $0.path(percentEncoded: false) }
        return (try? JSONSerialization.data(withJSONObject: values)).map { String(decoding: $0, as: UTF8.self) } ?? "{}"
    }
}
