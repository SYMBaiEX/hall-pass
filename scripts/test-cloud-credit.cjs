// Full loopback-only grading check with an ephemeral browser, database and real runner.
const assert = require('node:assert/strict')
const { chromium } = require('playwright')
const origin = 'http://127.0.0.1:7402'
function solution(prompt) {
  const [a,b] = prompt.match(/\d+(?:\.\d+)?/g).map(Number)
  const start='import sys\nv=list(map(int,sys.stdin.read().split()))[1:]\n'
  if(prompt.includes('qualify'))return start+`v=[x+${b} for x in v if x>${a}]\nprint(len(v),sum(v))`
  if(prompt.includes('subtotal'))return start+`n=sum(v)\nif n>=${Math.round(a*100)}: n-=n*${b}//100\nprint(f"{n/100:.2f}")`
  assert.match(prompt,/scores/)
  return start+`for x in v: print(min(x+${a},${b}))`
}
;(async()=>{
  const provider=await fetch('http://127.0.0.1:7411/.well-known/openid-configuration')
  assert.equal((await provider.json()).issuer,'http://127.0.0.1:7411')
  const browser=await chromium.launch({channel:'chrome'})
  try {
    const ctx=await browser.newContext()
    const r=await ctx.request.get(origin+'/api/auth/login?next=/lab')
    assert.equal(r.status(),200)
    const post=async(path,data={})=>{
      const response=await ctx.request.post(origin+'/api/'+path,{data,headers:{origin}})
      const body=await response.json()
      assert(response.ok(),path+' '+response.status()+' '+(body.error||''))
      return body
    }
    const me=await post('me')
    assert.equal(me.email,'local-test-user@hallpasslabs.test')
    const run=await post('run',{language:'typescript',source:"const a:number = 42; console.log(a)"})
    assert.equal(run.stdout.trim(),'42')
    const {id,prompt}=await post('assess/start')
    const data={id,source:solution(prompt)}
    const submission=await post('assess/submit',data)
    assert.equal(submission.passed,true,submission.feedback)
    const replay=await ctx.request.post(origin+'/api/assess/submit',{data,headers:{origin}})
    assert.equal(replay.status(),409)
    assert.equal((await post('assess/status')).verified,true)
    const synced=await post('sync',{actor:me.actor,cursor:0,ops:[]})
    assert(synced.changes.some(x=>x.kind==='verified' && x.key==='assessment:python-core' && x.value.exerciseId==='assessment:python-core' && x.value.revision==='python-core-v1'))
    await post('auth/sign-out')
    console.log('Cloud lab, TypeScript run, Python hidden grading, replay denial and verified sync passed')
  } finally {await browser.close()}
})().catch(err=>{console.error(err);process.exitCode=1})
