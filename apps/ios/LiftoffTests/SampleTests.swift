import Foundation
import Testing

@testable import Liftoff

struct SampleTests {
    @Test func unchangedCopyServesAgainAndChangedOneStays() throws {
        let folder = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        let sample = try #require(ModelDocument.samples.first)

        let first = try sample.ownCopy(in: folder)
        let sampleOfNextStart = try #require(sampleModels(airfoils: .library).first)
        #expect(try ModelDocument(content: sampleOfNextStart.write(inputs: sampleOfNextStart.inputs())).ownCopy(in: folder) == first)

        var changed = try ModelDocument(content: Data(contentsOf: first))
        changed.inputs.description = "Mine"
        let mine = try changed.content(fileName: first.lastPathComponent)
        try mine.write(to: first)

        let second = try sample.ownCopy(in: folder)
        #expect(second != first)
        #expect(try Data(contentsOf: first) == mine)
        #expect(try ModelDocument(content: Data(contentsOf: second)).inputs.variants.count == sample.inputs.variants.count)
    }
}
