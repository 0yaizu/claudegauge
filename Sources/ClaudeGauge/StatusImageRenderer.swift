import AppKit
import SwiftUI

/// ステータス項目のボタンには画像しか渡せないため、SwiftUI の View (ドーナツや横棒) を画像にする。
/// 色付き (輪を警告色で塗る) なのでテンプレート画像にはしない。
///
/// メニューバーが明るいか暗いかは、壁紙で決まり、ディスプレイごとに違うことがある。
/// そのため、黒文字と白文字の画像を両方作り、描画のたびに、描画先の外観を見て選ぶ。
@MainActor
enum StatusImageRenderer {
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
        renderer.scale = NSScreen.main?.backingScaleFactor ?? 2
        return renderer.nsImage ?? NSImage(size: .zero)
    }
}
