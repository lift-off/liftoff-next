import SwiftUI

/// The grid paper behind a drawing.
struct GridPaper: View {
    var body: some View {
        Canvas { context, size in
            let step = 14.0
            for isMajor in [false, true] {
                let grid = Path { path in
                    for (length, isVertical) in [(size.width, true), (size.height, false)] {
                        for index in 0...Int(length / step) where (index % 5 == 0) == isMajor {
                            let place = Double(index) * step
                            path.move(to: isVertical ? CGPoint(x: place, y: 0) : CGPoint(x: 0, y: place))
                            path.addLine(to: isVertical ? CGPoint(x: place, y: size.height) : CGPoint(x: size.width, y: place))
                        }
                    }
                }
                context.stroke(grid, with: .color(isMajor ? Color(.grid) : Color(.gridMinor)), lineWidth: 1)
            }
        }
        .background(Color(.paper))
        .ignoresSafeArea()
        .accessibilityHidden(true)
    }
}
