// Finder draws the two draggable icons and their labels. All coordinates
// below are in points measured from the top left of the disk window.
import AppKit

let width: CGFloat = 680, height: CGFloat = 532
func point(_ x: CGFloat, _ y: CGFloat) -> NSPoint { NSPoint(x: x, y: height-y) }
func rect(_ x: CGFloat, _ y: CGFloat, _ w: CGFloat, _ h: CGFloat) -> NSRect {
    NSRect(x: x, y: height-y-h, width: w, height: h)
}
func color(_ rgb: Int, _ alpha: CGFloat = 1) -> NSColor {
    NSColor(srgbRed: CGFloat(rgb >> 16)/255, green: CGFloat(rgb >> 8 & 255)/255,
            blue: CGFloat(rgb & 255)/255, alpha: alpha)
}
func shade(_ path: NSBezierPath, _ top: Int, _ bottom: Int) {
    NSGradient(starting: color(top), ending: color(bottom))!.draw(in: path, angle: -90)
}
func stroke(_ path: NSBezierPath, _ ink: NSColor, _ weight: CGFloat) {
    path.lineWidth = weight
    path.lineCapStyle = .round
    path.lineJoinStyle = .round
    ink.setStroke()
    path.stroke()
}
func sparkle(_ x: CGFloat, _ y: CGFloat, _ r: CGFloat, _ ink: NSColor) {
    let p = NSBezierPath()
    p.move(to: point(x, y-r))
    for (dx,dy) in [(r*0.22,-r*0.22),(r*0.8,0),(r*0.22,r*0.22),(0,r),
                    (-r*0.22,r*0.22),(-r*0.8,0),(-r*0.22,-r*0.22)] {
        p.line(to: point(x+dx, y+dy))
    }
    ink.setFill()
    p.fill()
}
func label(_ text: String, _ x: CGFloat, _ y: CGFloat, _ size: CGFloat,
           _ weight: NSFont.Weight, _ ink: NSColor, spacing: CGFloat = 0) {
    let label = NSAttributedString(string: text, attributes: [
        .font: NSFont.systemFont(ofSize: size, weight: weight), .kern: spacing, .foregroundColor: ink
    ])
    label.draw(at: point(x, y+label.size().height))
}

let logo = NSImage(contentsOfFile: "Art/Brand/HallPass.png")!
let dawn = NSImage(contentsOfFile: "Art/Installer/dawn.png")!
// The contact sheets contain six 512px square studies, left to right,
// top row first. Use a single cell at Retina resolution without resampling it twice.
let sheets = ["pilots", "wildlife", "objects"]
let choice = Int(CommandLine.arguments.dropFirst(2).first ?? "1") ?? -1
precondition((0...18).contains(choice), "Pass 1–18 for a mascot or 0 for a clean proof.")

func mascot() {
    guard choice > 0 else { return }
    let index = choice - 1
    let sheet = NSImage(contentsOfFile: "Art/Mascots/\(sheets[index / 6]).png")!
    let tile = NSRect(x: CGFloat(index % 3) * 512, y: index % 6 < 3 ? 512 : 0,
                      width: 512, height: 512)
    sheet.size = NSSize(width: 1536, height: 1024)
    sheet.draw(in: rect(456, 0, 159, 159), from: tile, operation: .sourceOver, fraction: 1)
}

func artwork() {
    NSGraphicsContext.current?.imageInterpolation = .high
    dawn.draw(in: rect(-60,-46,770,578))
    NSGradient(starting:color(0x112141,0.64),ending:color(0x08112a,0))!
        .draw(in:rect(0,0,width,366),angle:-90)
    // Use the same sky for standard and Retina displays.
    var seed: UInt64 = 1917
    func unit() -> CGFloat {
        seed = 6364136223846793005 &* seed &+ 1
        return CGFloat(seed >> 32) / CGFloat(UInt32.max)
    }
    for _ in 0..<290 {
        let x = unit()*width, y = unit()*370, radius = 0.5 + unit()*1.2
        if x < 389 && y < 163 && x > 38 && y > 20 { continue }
        color(0xbedcff, unit()*0.61).setFill()
        NSBezierPath(ovalIn:rect(x,y,radius,radius)).fill()
    }
    for (x,y,r) in [(CGFloat(403),CGFloat(67),CGFloat(7)),(636,39,5),(453,151,5),
                    (38,277,4),(642,213,6),(371,192,3),(306,317,5)] {
        sparkle(x,y,r,color(0xffc175))
    }
    logo.draw(in:rect(43,22,28,28))
    label("HALL PASS LABS",79,29,11,.bold,color(0xd6e2f6),spacing:2)
    label("Install Hall Pass",42,56,43,.bold,.white,spacing:-1.4)
    label("Drag Hall Pass into Applications.",45,114,17,.medium,color(0xe1eafb))
    label("Once it’s copied, eject this disk.",45,138,17,.regular,color(0xb9c9e6))
    mascot()

    for x: CGFloat in [149,531] {
        let ring = NSBezierPath(ovalIn:rect(x-73,176,146,146))
        shade(ring,0x283653,0x0d1325)
        stroke(ring,color(0xb8d4ff,0.55),1)
        stroke(NSBezierPath(ovalIn:rect(x-82,167,164,164)),color(0x7799d1,0.43),0.75)
        // Registration ticks around each docking position.
        for step in 0..<60 {
            let a = CGFloat(step) * .pi / 30
            let tick = NSBezierPath()
            let outer: CGFloat = step % 5 == 0 ? 88 : 85
            tick.move(to:point(x+82*cos(a),249+82*sin(a)))
            tick.line(to:point(x+outer*cos(a),249+outer*sin(a)))
            stroke(tick,color(0xabc5ee,step % 5 == 0 ? 0.68 : 0.36),1)
        }
        // Finder uses dark text over custom image backgrounds.
        let badge = NSBezierPath(roundedRect:rect(x-74,308,148,30),xRadius:15,yRadius:15)
        shade(badge,0xe9f1ff,0xb0c1de)
        stroke(badge,color(0xffffff,0.8),1)
    }
    let orbit = NSBezierPath()
    orbit.move(to:point(253,253))
    orbit.curve(to:point(424,250),controlPoint1:point(303,211),controlPoint2:point(373,211))
    orbit.setLineDash([2,7],count:2,phase:0)
    stroke(orbit,color(0xffb066),3)
    let arrow = NSBezierPath()
    arrow.move(to:point(414,233))
    arrow.line(to:point(426,251))
    arrow.line(to:point(405,254))
    stroke(arrow,color(0xffb066),3.5)
}

for scale in [1, 2] {
    let bitmap = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: Int(width)*scale,
        pixelsHigh: Int(height)*scale, bitsPerSample: 8, samplesPerPixel: 4,
        hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
    bitmap.size = NSSize(width: width,height: height)
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep:bitmap)
    artwork()
    NSGraphicsContext.restoreGraphicsState()
    let name = scale == 1 ? "install.png" : "install@2x.png"
    let url = URL(fileURLWithPath: CommandLine.arguments[1]).appendingPathComponent(name)
    try bitmap.representation(using:.png,properties:[:])!.write(to:url)
}
