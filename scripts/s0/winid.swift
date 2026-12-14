// 指定した PID が持つ窓の番号（CGWindowID）を出す。`screencapture -l <番号>` で自分の窓だけを撮るために使う（scripts/s0/measure.py）。
// 出力（1 行 1 窓）: 番号 幅x高さ layer=層 onscreen=真偽。teraviewer の scripts/winid.swift から流用（同じ作者）
import CoreGraphics
import Foundation

let pid = Int32(CommandLine.arguments[1]) ?? 0
let list = CGWindowListCopyWindowInfo([.optionAll], kCGNullWindowID) as? [[String: Any]] ?? []
for w in list where (w[kCGWindowOwnerPID as String] as? Int32) == pid {
    let num = w[kCGWindowNumber as String] as? Int ?? 0
    let layer = w[kCGWindowLayer as String] as? Int ?? 0
    let b = w[kCGWindowBounds as String] as? [String: Double] ?? [:]
    let onscreen = w[kCGWindowIsOnscreen as String] as? Bool ?? false
    print(num, "\(Int(b["Width"] ?? 0))x\(Int(b["Height"] ?? 0))", "layer=\(layer)", "onscreen=\(onscreen)")
}
