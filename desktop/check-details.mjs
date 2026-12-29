// Optional local verifier. Only aggregate counts go to stdout.
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {join} from 'node:path'

const dir = process.argv[2]
assert.ok(dir, 'Pass the directory containing one completed snapshot')
const snapshot = JSON.parse(readFileSync(join(dir, 'snapshot.json'), 'utf8'))
const data = readFileSync(join(dir, 'details.msw'))
assert.equal(data.subarray(0, 4).toString(), 'MSW1')
const blocks = new Set()
function block(offset) {
  assert.ok(offset >= 12 && !blocks.has(offset))
  blocks.add(offset)
  const start = offset + 4
  const end = start + data.readUInt32LE(offset)
  assert.ok(end <= data.length)
  return JSON.parse(data.subarray(start, end))
}
let entries = 0, files = 0, pages = 0
function walk(offset, parent) {
  const index = block(offset)
  let count = 0
  for (const pointer of index.pages) {
    const rows = block(pointer)
    assert.equal(rows.length, Math.min(100, index.count - count))
    pages++
    for (const [path, bytes, , child, , , , directory] of rows) {
      entries++
      count++
      if (parent) assert.equal(path.slice(0, path.lastIndexOf('/')), parent)
      if (child) {
        assert.ok(directory)
        walk(child, path === '.' ? '' : path)
      }
      if (!directory && bytes != null) files++
    }
  }
  assert.equal(count, index.count)
}
walk(Number(data.readBigUInt64LE(4)), null)
assert.equal(entries, snapshot.rows.length + snapshot.omitted)
assert.equal(files, snapshot.total[3] ?? 0)
console.log('PASS', {entries, files, pages})
