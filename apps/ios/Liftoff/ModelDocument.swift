import SwiftUI
import UniformTypeIdentifiers

extension UTType {
    static let liftoffModel = UTType(exportedAs: "ch.idev.liftoff.model")
    static let oldLiftoffModel = UTType(importedAs: "ch.idev.liftoff.old-model")
}

extension Airfoils {
    static let shipped = Airfoils(folder: Bundle.main.url(forResource: "airfoils", withExtension: nil)?.path ?? "")
}

struct ModelDocument: FileDocument {
    static let readableContentTypes = [UTType.liftoffModel]

    /// The file as it was read. Everything the user changes is in `inputs`.
    let file: OpenModel
    var inputs: ModelInputs

    private init(_ file: OpenModel) {
        self.file = file
        inputs = file.inputs()
    }

    init(content: Data) throws {
        do {
            self.init(try OpenModel.read(content: content, airfoils: .shipped))
        } catch let error as FileError {
            throw ReadProblem(error: error)
        }
    }

    init(configuration: ReadConfiguration) throws {
        try self.init(content: configuration.file.regularFileContents ?? Data())
    }

    static func new() -> ModelDocument {
        ModelDocument(OpenModel.newModel(name: String(localized: "New Model"), airfoils: .shipped))
    }

    static let samples = sampleModels(airfoils: .shipped).map { ModelDocument($0) }

    @MainActor
    static func imported(from url: URL) throws -> ModelDocument {
        let isScoped = url.startAccessingSecurityScopedResource()
        defer { if isScoped { url.stopAccessingSecurityScopedResource() } }
        do {
            let content = try Data(contentsOf: url)
            let model = try OpenModel.importOld(content: content, fileName: url.lastPathComponent, airfoils: .shipped)
            ImportNotes.unread = model.notes()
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
}

/// The system saves an imported model and opens it again, so the notes wait here for the user.
@MainActor
enum ImportNotes {
    static var unread: [ImportNote] = []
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
