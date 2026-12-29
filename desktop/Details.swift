import Darwin
import Foundation

enum DetailError: Error { case invalid }

struct Entry: Decodable {
  let path: String
  let allocated, logical: UInt64?
  let child, device, inode: UInt64
  let reason: String?
  let directory: Bool
  let errors: UInt64

  init(from decoder: Decoder) throws {
    var values = try decoder.unkeyedContainer()
    path = try values.decode(String.self)
    allocated = try values.decodeIfPresent(UInt64.self)
    logical = try values.decodeIfPresent(UInt64.self)
    child = try values.decode(UInt64.self)
    device = try values.decode(UInt64.self)
    inode = try values.decode(UInt64.self)
    reason = try values.decodeIfPresent(String.self)
    directory = try values.decode(Bool.self)
    errors = try values.decode(UInt64.self)
  }

  // A snapshot is never authority to open an arbitrary URL or launch a file.
  func checkedURL(home: URL) -> URL? {
    guard allocated != nil, inode != 0, !path.utf8.contains(0) else { return nil }
    var url = home
    var info = stat()
    guard lstat(url.path, &info) == 0, UInt64(UInt32(bitPattern: info.st_dev)) == device else {
      return nil
    }
    if path != "." {
      for part in path.split(separator: "/", omittingEmptySubsequences: false) {
        guard !part.isEmpty, part != ".", part != ".." else { return nil }
        url.appendPathComponent(String(part), isDirectory: false)
        guard lstat(url.path, &info) == 0, info.st_mode & S_IFMT != S_IFLNK,
          info.st_flags & 0x4000_0000 == 0,
          UInt64(UInt32(bitPattern: info.st_dev)) == device
        else { return nil }
      }
    }
    guard info.st_ino == inode, info.st_mode & S_IFMT == (directory ? S_IFDIR : S_IFREG) else {
      return nil
    }
    return url
  }
}

struct DirectoryIndex: Decodable {
  let count: Int
  let pages: [UInt64]
}

final class Details {
  private let file: FileHandle
  private(set) var root: UInt64 = 0

  init(url: URL) throws {
    let fd = open(url.path, O_RDONLY | O_NOFOLLOW_ANY | O_NONBLOCK)
    guard fd >= 0 else { throw DetailError.invalid }
    file = FileHandle(fileDescriptor: fd, closeOnDealloc: true)
    var st = stat()
    guard fstat(fd, &st) == 0, st.st_mode & S_IFMT == S_IFREG,
      try file.read(upToCount: 4) == Data("MSW1".utf8)
    else { throw DetailError.invalid }
    root = try number(8)
  }

  private func number(_ length: Int) throws -> UInt64 {
    guard let data = try file.read(upToCount: length), data.count == length else {
      throw DetailError.invalid
    }
    return data.reversed().reduce(0) { ($0 << 8) | UInt64($1) }
  }

  func read<T: Decodable>(_ offset: UInt64) throws -> T {
    guard offset >= 12, offset < UInt64(Int64.max) else { throw DetailError.invalid }
    try file.seek(toOffset: offset)
    let n = try number(4)
    guard n > 0, n <= 16 * 1024 * 1024, let data = try file.read(upToCount: Int(n)),
      data.count == Int(n)
    else { throw DetailError.invalid }
    return try JSONDecoder().decode(T.self, from: data)
  }
}
