import { test } from 'node:test'
import assert from 'node:assert/strict'
import { executeInSandbox, loadRunnerAssets, probeRuntime, languages } from '../services/runner/sandbox.js'

const programs = {
  python: 'print(input())',
  javascript: "console.log(require('fs').readFileSync(0,'utf8').trim())",
  typescript: "const msg: string = 'hello'; console.log(msg)",
  rust: 'fn main() { println!("hello"); }',
  go: 'package main\nimport "fmt"\nfunc main(){fmt.Println("hello")}',
  cpp: '#include <iostream>\nint main(){std::cout<<"hello";}',
  c: '#include <stdio.h>\nint main(void){puts("hello");}'
}
const assets = await loadRunnerAssets()
await probeRuntime(assets.runtime)
for (const language of languages) {
  test(language, async () => {
    const result = await executeInSandbox({language,source:programs[language],stdin:'hello\n'},assets)
    assert.equal(result.exitCode,0,result.stderr)
    assert.equal(result.stdout.trim(),'hello')
  })
}
