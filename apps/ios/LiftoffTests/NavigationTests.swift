import CoreGraphics
import Testing

@testable import Liftoff

struct NavigationTests {
    @Test func everyPageIsInOneArea() {
        let pages = PageArea.allCases.flatMap(\.pages)
        #expect(pages.count == ModelPage.allCases.count)
        #expect(Set(pages) == Set(ModelPage.allCases))
    }

    @Test func theSidebarHasTheAreasOfThePhone() {
        for (area, pages) in ModelSidebar.sections {
            #expect(Set(pages) == Set(area.pages).subtracting([.airfoils]))
        }
        #expect(ModelSidebar.sections.map(\.area) == PageArea.allCases)
    }

    @Test(arguments: [
        (CGSize(width: 402, height: 750), PageNavigation.tabs), (CGSize(width: 780, height: 340), .tabsBeside),
        (CGSize(width: 834, height: 1100), .sidebar), (CGSize(width: 1210, height: 760), .sidebar), (CGSize(width: 400, height: 1100), .tabs),
    ]) func theBarsFitTheScreen(size: CGSize, navigation: PageNavigation) {
        #expect(PageNavigation(for: size) == navigation)
    }
}
