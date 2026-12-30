import Foundation
import UniformTypeIdentifiers

extension UTType {
    static let liftoffModel = UTType(exportedAs: "ch.idev.liftoff.model")
    static let oldLiftoffModel = UTType(importedAs: "ch.idev.liftoff.old-model")
}

extension Airfoils {
    /// The shipped airfoils and the ones of the user. `Storage` changes their folder.
    static let library = Airfoils(
        shippedFolder: Bundle.main.url(forResource: "airfoils", withExtension: nil)?.path ?? "",
        ownFolder: ModelFolder(url: .documentsDirectory).airfoilFolder.path(percentEncoded: false)
    )
}

struct ModelDocument: Sendable {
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

    /// In Files, the user renames the file and not the model. So the model follows its file.
    func content(fileName: String) throws -> Data {
        var inputs = inputs
        inputs.name = (fileName as NSString).deletingPathExtension
        do {
            return try file.write(inputs: inputs)
        } catch let error as FileError {
            throw ReadProblem(error: error)
        }
    }

    /// The same content as a model of its own.
    func duplicate() -> ModelDocument {
        var copy = self
        copy.file = file.duplicate()
        for index in copy.inputs.variants.indices { copy.inputs.variants[index].sparBuild = nil }
        return copy
    }

    /// A file that the user can change. An unchanged copy serves again.
    func ownCopy(in folder: URL) throws -> URL {
        for number in 1... {
            let url = folder.appending(path: ModelFolder.fileName(for: number == 1 ? inputs.name : "\(inputs.name) \(number)"))
            guard let present = try? Data(contentsOf: url) else { return try ModelFolder(url: folder).add(duplicate()) }
            if let copy = try? ModelDocument(content: present), hasSameValues(as: copy) { return url }
        }
        fatalError("There is always a free number.")
    }

    private func hasSameValues(as other: ModelDocument) -> Bool {
        var inputs = other.inputs
        inputs.name = self.inputs.name
        return inputs == self.inputs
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
