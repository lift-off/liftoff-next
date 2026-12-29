import Foundation
import Testing

@testable import Liftoff

final class ModelFolderTests {
    private let folder = ModelFolder(url: .temporaryDirectory.appending(path: UUID().uuidString, directoryHint: .isDirectory))
    private let other = ModelFolder(url: .temporaryDirectory.appending(path: UUID().uuidString, directoryHint: .isDirectory))

    deinit {
        for folder in [folder, other] { try? FileManager.default.removeItem(at: folder.url) }
    }

    private func names(in folder: ModelFolder) -> Set<String> {
        Set(folder.files().map(\.url.lastPathComponent))
    }

    @Test func aNewFileReplacesNoOther() throws {
        let first = try folder.add(.new(), named: "A/B")
        let second = try folder.add(.new(), named: "A/B")
        #expect(first.lastPathComponent == "A-B.liftoff")
        #expect(second.lastPathComponent == "A-B 2.liftoff")
        #expect(try ModelDocument(content: Data(contentsOf: second)).inputs.name == "A-B 2")
    }

    @Test func renamingChangesFileAndModelButReplacesNothing() throws {
        let file = try folder.add(.new(), named: "A")
        try folder.add(.new(), named: "B")
        #expect(throws: ModelFolder.Taken.self) { try ModelFolder.rename(file, to: "B") }
        let renamed = try ModelFolder.rename(file, to: "C")
        try ModelFolder.writeName(into: renamed)
        #expect(names(in: folder) == ["B.liftoff", "C.liftoff"])
        #expect(try ModelDocument(content: Data(contentsOf: renamed)).inputs.name == "C")
        #expect(try ModelFolder.rename(renamed, to: "c").lastPathComponent == "c.liftoff")
    }

    @Test func theListHasSubfoldersButNoAirfoils() throws {
        try folder.add(.new(), named: "A")
        try ModelFolder(url: folder.url.appending(path: "Club")).add(.new(), named: "B")
        try ModelFolder(url: folder.airfoilFolder).add(.new(), named: "Airfoil")
        #expect(names(in: folder) == ["A.liftoff", "B.liftoff"])
        #expect(Array(folder.airfoilState().keys) == ["Airfoil.liftoff"])
    }

    @Test func aFileThatIsOnlyInTheCloudIsInTheList() throws {
        try FileManager.default.createDirectory(at: folder.url, withIntermediateDirectories: true)
        try Data().write(to: folder.url.appending(path: ".Far away.liftoff.icloud"))
        let file = try #require(folder.files().first)
        #expect(file.url.lastPathComponent == "Far away.liftoff")
        #expect(!file.isHere)
        #expect(try folder.add(.new(), named: "Far away").lastPathComponent == "Far away 2.liftoff")
    }

    @Test func movingKeepsSubfoldersAndBothModelsWithTheSameName() throws {
        try folder.add(.new(), named: "A")
        try ModelFolder(url: folder.url.appending(path: "Club")).add(.new(), named: "B")
        try other.add(.new(), named: "A")
        #expect(folder.moveModels(to: other).isEmpty)
        #expect(names(in: folder).isEmpty)
        #expect(names(in: other) == ["A.liftoff", "A 2.liftoff", "B.liftoff"])
        #expect(FileManager.default.fileExists(atPath: other.url.appending(path: "Club/B.liftoff").path))
    }

    @Test func movingIntoASubfolderEnds() throws {
        let inner = ModelFolder(url: folder.url.appending(path: "Inner"))
        try folder.add(.new(), named: "A")
        try inner.add(.new(), named: "B")
        #expect(folder.moveModels(to: inner).isEmpty)
        #expect(names(in: inner) == ["A.liftoff", "B.liftoff"])
        #expect(names(in: folder) == names(in: inner))
    }

    @Test func deletingRemovesTheFile() throws {
        let file = try folder.add(.new(), named: "A")
        try ModelFolder.delete(file)
        #expect(names(in: folder).isEmpty)
    }
}

@MainActor
final class OpenFileTests {
    private let folder = ModelFolder(url: .temporaryDirectory.appending(path: UUID().uuidString, directoryHint: .isDirectory))

    deinit { try? FileManager.default.removeItem(at: folder.url) }

    @Test func aChangeIsSavedAndCanBeUndone() async throws {
        let url = try folder.add(.new(), named: "A")
        let file = OpenFile(url, isNew: true)
        try #require(await file.open())
        var changed = file.model
        changed.inputs.description = "Mine"
        file.change(to: changed)
        #expect(file.undoManager.canUndo)
        await file.rename(to: "B")
        await file.close()

        let again = OpenFile(folder.url.appending(path: "B.liftoff"))
        try #require(await again.open())
        #expect(again.model.inputs.description == "Mine")
        #expect(again.model.inputs.name == "B")
        #expect(folder.files().count == 1)
        await again.close()
    }

    @Test func undoGoesBackAndRedoForward() async throws {
        let file = OpenFile(try folder.add(.new(), named: "A"))
        try #require(await file.open())
        var changed = file.model
        changed.inputs.description = "Mine"
        file.change(to: changed)
        file.undoManager.undo()
        #expect(file.model.inputs.description == nil)
        file.undoManager.redo()
        #expect(file.model.inputs.description == "Mine")
        await file.close()
    }

    @Test func nothingStaysOfANewModelThatNobodyChanged() async throws {
        let file = OpenFile(try folder.add(.new(), named: "A"), isNew: true)
        try #require(await file.open())
        await file.close()
        #expect(folder.files().isEmpty)
    }

    @Test func aDamagedFileIsAProblem() async throws {
        let url = try folder.add(.new(), named: "A")
        try Data("?".utf8).write(to: url)
        let file = OpenFile(url)
        #expect(await !file.open())
        try await Task.sleep(for: .milliseconds(100))
        #expect(file.problem != nil)
        #expect(try Data(contentsOf: url) == Data("?".utf8))
    }

    @Test func aChangeOfAnotherDeviceAppears() async throws {
        let url = try folder.add(.new(), named: "A")
        let file = OpenFile(url)
        try #require(await file.open())
        var other = try ModelDocument(content: Data(contentsOf: url))
        other.inputs.description = "From the iPad"
        let content = try other.content(fileName: "A.liftoff")
        try await inBackground {
            // The file system counts in steps of time.
            Thread.sleep(forTimeInterval: 1.1)
            var problem: NSError?
            NSFileCoordinator().coordinate(writingItemAt: url, options: .forReplacing, error: &problem) { try? content.write(to: $0, options: .atomic) }
        }
        for _ in 0..<50 where file.model.inputs.description == nil { try await Task.sleep(for: .milliseconds(100)) }
        #expect(file.model.inputs.description == "From the iPad")
        await file.close()
    }
}
