import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import test from 'node:test'

test('the signed-in certificate starts with the shared Mac sample and its practice disclosure', async () => {
  const sheet = await readFile('../Art/Brand/Certificate.svg', 'utf8')
  const html = await readFile('.study/certificates.html', 'utf8')
  assert(html.includes(sheet.trim()))
  assert.match(sheet, /Self-reported practice.*No academic credit/i)
  assert.match(sheet, /id="recipient"[^>]*>Sample Learner</)
  assert.match(html, /id="print-paper"[^>]+hidden/)
  assert.doesNotMatch(html, /No paid plan is available/)
})
