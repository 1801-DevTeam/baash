// SPDX-License-Identifier: GPL-3.0-or-later
import AppKit
import Foundation

for arg in CommandLine.arguments.dropFirst() {
    let source = try Data(contentsOf: URL(fileURLWithPath: arg))
    let props = try PropertyListSerialization.propertyList(from: source, format: nil) as! [String: Any]
    let fields = props.keys.filter { $0.hasSuffix("Color") }
    precondition(fields.count == 21)
    for key in fields {
        let data = props[key] as! Data
        let color = try NSKeyedUnarchiver.unarchivedObject(ofClass: NSColor.self, from: data)!
        let alpha: CGFloat = (key == "BackgroundColor" && arg.contains("Glass")) ? 0.88 : 1
        precondition(abs(color.alphaComponent - alpha) < 0.001)
    }
    print("Decoded \(fields.count) colors for \(props["name"]!)")
}
