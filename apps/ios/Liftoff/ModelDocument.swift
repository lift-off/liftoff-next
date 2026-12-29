import SwiftUI
import UniformTypeIdentifiers

extension UTType {
    static let liftoffModel = UTType(exportedAs: "ch.idev.liftoff.model")
    static let oldLiftoffModel = UTType(importedAs: "ch.idev.liftoff.old-model")
}

extension Airfoils {
    /// The shipped airfoils and the ones of the user.
    static let library = Airfoils(
        shippedFolder: Bundle.main.url(forResource: "airfoils", withExtension: nil)?.path ?? "",
        ownFolder: URL.applicationSupportDirectory.appending(path: "Airfoils").path
    )
}

struct ModelDocument: FileDocument {
    static let readableContentTypes = [UTType.liftoffModel]

    /// The file as it was read. Everything the user changes is in `inputs`, except for airfoils.
    var file: OpenModel
    var inputs: ModelInputs

    private init(_ file: OpenModel) {
        self.file = file
        inputs = file.inputs()
    }

    init(content: Data) throws {
        do {
            self.init(try OpenModel.read(content: content, airfoils: .library))
        } catch let error as FileError {
            throw ReadProblem(error: error)
        }
    }

    init(configuration: ReadConfiguration) throws {
        try self.init(content: configuration.file.regularFileContents ?? Data())
    }

    static func new() -> ModelDocument {
        ModelDocument(OpenModel.newModel(name: String(localized: "New Model"), airfoils: .library))
    }

    static let samples = sampleModels(airfoils: .library).map { ModelDocument($0) }

    static func imported(from url: URL) throws -> ModelDocument {
        let isScoped = url.startAccessingSecurityScopedResource()
        defer { if isScoped { url.stopAccessingSecurityScopedResource() } }
        do {
            let content = try Data(contentsOf: url)
            let model = try OpenModel.importOld(content: content, fileName: url.lastPathComponent, airfoils: .library)
            return ModelDocument(model)
        } catch let error as FileError {
            throw ReadProblem(error: error)
        }
    }

    func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
        FileWrapper(regularFileWithContents: try content(fileName: configuration.existingFile?.filename))
    }

    /// In Files, the user renames the file and not the model. So the model follows its file.
    func content(fileName: String?) throws -> Data {
        var inputs = inputs
        if let name = fileName.map({ ($0 as NSString).deletingPathExtension }), !name.isEmpty {
            inputs.name = name
        }
        do {
            return try file.write(inputs: inputs)
        } catch let error as FileError {
            throw ReadProblem(error: error)
        }
    }

    /// Still as `new()` made it. Then a sample can take its place without loss.
    var isUntouched: Bool {
        guard inputs.variants.count == 1, inputs.description == nil, var fresh = Self.fresh else { return false }
        fresh.id = inputs.variants[0].id
        fresh.name = inputs.variants[0].name
        return inputs.variants[0] == fresh
    }

    private static let fresh = new().inputs.variants.first
}

struct ReadProblem: LocalizedError {
    let error: FileError

    var errorDescription: String? {
        switch error {
        case .Unreadable: String(localized: "Liftoff cannot read this file. It contains something else or is damaged.")
        case .NoWing: String(localized: "The model has no complete wing.")
        case .NewerVersion: String(localized: "The file comes from a newer version of Liftoff.")
        case .Invalid: String(localized: "A value in the model is not valid.")
        }
    }
}
