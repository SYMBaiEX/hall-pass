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
let sunrise = NSImage(contentsOfFile: "Art/Installer/sunrise.webp")!

func astronaut() {
    NSGraphicsContext.saveGraphicsState()
    var transform = AffineTransform()
    transform.translate(x: 560, y: height-85)
    transform.rotate(byDegrees: -13)
    transform.translate(x: 0, y: -height)
    (transform as NSAffineTransform).concat()
    func panel(_ x: CGFloat, _ y: CGFloat, _ w: CGFloat, _ h: CGFloat, _ r: CGFloat,
               _ top: Int = 0xffffff, _ bottom: Int = 0x91abc9) {
        let path = NSBezierPath(roundedRect: rect(x,y,w,h), xRadius: r, yRadius: r)
        stroke(path, color(0x142644), 2.5)
        shade(path, top, bottom)
    }
    func limb(_ x: CGFloat, _ y: CGFloat, _ dx: CGFloat, _ dy: CGFloat) {
        let path = NSBezierPath()
        path.move(to: point(x,y))
        path.line(to: point(dx,dy))
        stroke(path, color(0x142644), 18)
        stroke(path, color(0xaec1d9), 15)
        stroke(path, color(0xf1f7ff), 10)
    }
    // Boots, life support pack and two mittens, one waving.
    limb(-10,30,-17,50)
    limb(9,30,14,47)
    panel(-29,44,21,13,6,0xc2d2e9,0x6483a5)
    panel(7,42,20,13,6,0xc2d2e9,0x6483a5)
    panel(-27,2,54,35,9,0x6083a9,0x253e64)
    limb(-17,14,-34,26)
    panel(-44,19,16,16,8)
    limb(17,16,34,14)
    limb(34,14,42,-4)
    panel(34,-17,17,22,8)
    panel(30,-11,9,12,4)
    panel(-19,2,38,38,12)
    panel(-11,15,22,17,4,0x354860,0x101a32)
    logo.draw(in: rect(-7,16,14,14))
    // Helmet, reflective visor and constellation.
    panel(-39,-28,78,31,9,0xfab759,0xd9781c)
    panel(-34,-47,68,61,30)
    panel(-28,-37,56,44,22,0x244975,0x070e1f)
    let glint = NSBezierPath()
    glint.move(to: point(-21,-22))
    glint.curve(to: point(-7,-32), controlPoint1: point(-20,-28), controlPoint2: point(-13,-32))
    stroke(glint,color(0x97d4ff,0.77),3)
    for x: CGFloat in [-10,10] {
        color(0xffcb77).setFill()
        NSBezierPath(roundedRect: rect(x-2,-20,4,9), xRadius: 2,yRadius: 2).fill()
    }
    let smile = NSBezierPath()
    smile.move(to: point(-4,-9))
    smile.curve(to: point(4,-9), controlPoint1: point(-2,-5), controlPoint2: point(2,-5))
    stroke(smile,color(0xffcb77),2)
    sparkle(16,-28,4,color(0xd2eeff))
    NSGraphicsContext.restoreGraphicsState()
}

func artwork() {
    let sky = NSBezierPath(rect: rect(0,0,width,height))
    shade(sky,0x0b1323,0x03050a)
    sunrise.draw(in: rect(0,0,width,532))
    NSGradient(starting:color(0x080e1b),ending:color(0x080e1b,0))!
        .draw(in:rect(0,0,width,326),angle:-90)
    // Use the same sky for standard and Retina displays.
    var seed: UInt64 = 1917
    func unit() -> CGFloat {
        seed = 6364136223846793005 &* seed &+ 1
        return CGFloat(seed >> 32) / CGFloat(UInt32.max)
    }
    for _ in 0..<470 {
        let x = unit()*width, y = unit()*370, radius = 0.5 + unit()*1.2
        if x < 495 && y < 145 && x > 38 && y > 20 { continue }
        color(0xbedcff, unit()*0.61).setFill()
        NSBezierPath(ovalIn:rect(x,y,radius,radius)).fill()
    }
    for (x,y,r) in [(CGFloat(481),CGFloat(63),CGFloat(6)),(629,47,8),(500,135,4),
                     (40,283,5),(636,214,6),(333,171,4),(284,302,4)] {
        sparkle(x,y,r,color(0xffcb77))
    }
    logo.draw(in:rect(44,26,30,30))
    label("HALL PASS LABS",82,34,11,.bold,color(0xd3deef),spacing:2)
    label("Welcome to Hall Pass",44,65,35,.bold,.white,spacing:-1)
    label("Drag Hall Pass to Applications, then eject this disk.",46,116,16,.medium,color(0xd1dbee))
    let cord = NSBezierPath()
    cord.move(to:point(570,114))
    cord.curve(to:point(704,124),controlPoint1:point(611,210),controlPoint2:point(641,63))
    stroke(cord,color(0x9cb7e2,0.55),2)
    astronaut()
    for x: CGFloat in [158,522] {
        let ring = NSBezierPath(ovalIn:rect(x-78,161,156,156))
        shade(ring,0x27344c,0x0b101e)
        stroke(ring,color(0x7589ad,0.65),1)
        stroke(NSBezierPath(ovalIn:rect(x-86,153,172,172)),color(0x6689bd,0.28),1)
        // Finder uses dark text over custom image backgrounds.
        color(0xeff4ff).setFill()
        NSBezierPath(roundedRect:rect(x-72,299,144,32),xRadius:16,yRadius:16).fill()
    }
    let orbit = NSBezierPath()
    orbit.move(to:point(259,245))
    orbit.curve(to:point(416,234),controlPoint1:point(310,199),controlPoint2:point(364,207))
    orbit.setLineDash([3,7],count:2,phase:0)
    stroke(orbit,color(0xffc671),2.6)
    let arrow = NSBezierPath()
    arrow.move(to:point(407,219))
    arrow.line(to:point(420,236))
    arrow.line(to:point(399,239))
    stroke(arrow,color(0xffc671),3.5)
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
