// Operator check. Verify the newest local receipt against the uploaded iCloud copy.
import Foundation

func verify() throws -> Bool {
    let fm = FileManager.default
    let root = fm.homeDirectoryForCurrentUser.appendingPathComponent("Library/Application Support/Hall Pass Recovery")
    let config = try JSONSerialization.jsonObject(with: Data(contentsOf: root.appendingPathComponent("config.json")))
    guard let path = (config as? [String: Any])?["receiptMirror"] as? String else { return false }
    let mirror = URL(fileURLWithPath: path, isDirectory: true)
    let local = root.appendingPathComponent("pins")
    func latest(_ directory: URL) throws -> String? {
        let names = try fm.contentsOfDirectory(atPath: directory.path)
        guard !names.contains(where: { $0.hasSuffix(".icloud") }) else { return nil }
        return names.filter { $0.hasSuffix(".json") }.max()
    }
    guard let name = try latest(local), name == (try latest(mirror)) else { return false }
    let copy = mirror.appendingPathComponent(name)
    let values = try copy.resourceValues(forKeys: [.isUbiquitousItemKey, .ubiquitousItemIsUploadedKey,
                                                  .ubiquitousItemHasUnresolvedConflictsKey, .ubiquitousItemUploadingErrorKey])
    guard values.isUbiquitousItem == true, values.ubiquitousItemIsUploaded == true,
          values.ubiquitousItemHasUnresolvedConflicts != true, values.ubiquitousItemUploadingError == nil else { return false }
    return try Data(contentsOf: copy) == Data(contentsOf: local.appendingPathComponent(name))
}
guard (try? verify()) == true else {
    print("Unable to confirm the newest iCloud receipt. Check upload status and receipt consistency.")
    exit(1)
}
print("The latest receipt matches and iCloud reports it uploaded.")
