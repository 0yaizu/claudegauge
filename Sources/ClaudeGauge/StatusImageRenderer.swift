import AppKit
import SwiftUI

@MainActor
enum StatusImageRenderer {
    /// HiDPIでないモニターに接続するとretinaディスプレイ側のアイコンの解像度が落ちるのでサイズを2倍にしてレンダリングする
    private static let scale: CGFloat = 2

    /// メニューバーの明暗は壁紙で決まり、ディスプレイごとに違うことがある。
    /// そのため黒と白の2枚を作っておき、描画のたびに描画先の外観で選ぶ。
    static func render(_ content: (_ ink: Color) -> some View) -> NSImage {
        let light = bitmap(content(.black))
        let dark = bitmap(content(.white))
        let image = NSImage(size: dark.size, flipped: false) { @Sendable rect in
            let appearance = NSAppearance.currentDrawing().bestMatch(from: [.aqua, .darkAqua])
            (appearance == .darkAqua ? dark : light).draw(in: rect)
            return true
        }
        image.isTemplate = false
        return image
    }

    private static func bitmap(_ content: some View) -> NSImage {
        let renderer = ImageRenderer(content: content)
        renderer.scale = Self.scale
        return renderer.nsImage ?? NSImage(size: .zero)
    }
}
