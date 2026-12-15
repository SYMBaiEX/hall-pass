const pages = [
  ['home', 'Hall Pass dashboard with lesson progress and chapter shortcuts'],
  ['paths', 'Learning paths', 'Choose a subject or follow the study plan across six paths. Search by course, topic or lesson.'],
  ['code', 'Python editor beside a binary search lesson', 'Trace a binary search, then write and test your own solution beside the example.'],
  ['practice', 'Practice queue', 'Review missed exercises or return to a topic when it comes due.'],
  ['awards', 'The achievement collection', 'Track 45 medals and see exactly what you need to earn the next one.'],
  ['market', 'Course marketplace', 'Try a community course from the bundled catalog, or write and import your own.']
]
const preview = document.querySelector('.preview')
const shot = preview.querySelector('img')
const caption = document.querySelector('figcaption')
pages[0].push(caption.textContent)
const choices = document.querySelectorAll('.choices button')
choices.forEach((button, index) => button.onclick = () => {
  choices.forEach(item => item.setAttribute('aria-pressed',item === button))
  const [name, alt, description] = pages[index]
  preview.href = shot.src = 'media/' + name + '.png'
  shot.alt = alt
  caption.textContent = description
})
const dialog = document.querySelector('dialog')
const viewer = document.querySelector('#viewer')
for (const link of [preview,document.querySelector('.watch')]) {
  link.onclick = event => {
    if (!dialog.showModal || event.metaKey || event.ctrlKey) return
    event.preventDefault()
    const still = link === preview
    const media = document.createElement(still ? 'img' : 'video')
    if (still) media.alt = shot.alt
    else media.controls = media.autoplay = true
    media.src = link.href
    viewer.replaceChildren(media)
    viewer.scrollLeft = 0
    dialog.showModal()
  }
}
dialog.onclose = () => viewer.replaceChildren()
dialog.onclick = event => { if (event.target === dialog) dialog.close() }

// Project the dashboard's globe into the plane of its segmented progress dial.
const canvas = document.querySelector('#dial')
function draw(){
  const scale = Math.min(3, devicePixelRatio) * canvas.clientWidth / 720
  canvas.width = 720 * scale
  canvas.height = 590 * scale
  const ctx = canvas.getContext('2d')
  ctx.scale(scale, scale)
  ctx.translate(360,295)
  const tau = 2*Math.PI
  function glow(x,y,r,color){
    const g = ctx.createRadialGradient(x,y,0,x,y,r)
    g.addColorStop(0,color)
    g.addColorStop(1,'transparent')
    ctx.fillStyle=g
    ctx.fillRect(x-r,y-r,2*r,2*r)
  }
  function arc(r,from=0,to=tau,width=1,color='#ffffff35',ry=r){
    ctx.beginPath()
    ctx.ellipse(0,0,r,ry,0,from,to)
    ctx.strokeStyle=color
    ctx.lineWidth=width
    ctx.stroke()
  }
  glow(0,0,295,'#888')
  let seed=43
  function rand(){seed=seed*16807%2147483647;return seed/2147483647}
  for(let n=0;n<66000;n++){
    const a=rand()*tau,r=300*Math.sqrt(rand())
    ctx.fillStyle=rand()<.5?'#fff':'#000'
    ctx.globalAlpha=(1-r/300)*rand()*.65
    ctx.fillRect(r*Math.cos(a)*1.15,r*Math.sin(a),1,1)
  }
  ctx.globalAlpha=1
  ctx.lineCap='round'
  for(let i=0;i<180;i++) arc(i%5?222:225,i*tau/180,i*tau/180+.0005,i%5?3:6,'#ffffff46')
  for(let i=0;i<24;i++) arc(202,i*tau/24+.023,(i+1)*tau/24-.023,i>=14&&i<18?5:2,i>=14&&i<18?'#eee':'#ffffff55')
  arc(178);arc(168,0,tau,1,'#ffffff26')
  ctx.save()
  ctx.rotate(-.35)
  arc(316,Math.PI,tau,1.2,'#ffffff89',62)
  ctx.restore()
  ctx.save()
  ctx.rotate(-.31)
  arc(138)
  const surface=ctx.createRadialGradient(-94,-92,0,-35,-42,183)
  surface.addColorStop(0,'#999')
  surface.addColorStop(.4,'#3e3e3e')
  surface.addColorStop(.85,'#090909')
  surface.addColorStop(1,'#232323')
  ctx.fillStyle=surface
  ctx.fill()
  ctx.restore()
  ctx.save()
  ctx.rotate(-.31)
  arc(138);ctx.clip()
  for(let i=-8;i<=8;i++){
    const a=i*tau/36
    ctx.save()
    ctx.translate(0,138*Math.sin(a)*.973)
    arc(138*Math.cos(a),0,Math.PI,.9,'#ffffff80',138*Math.cos(a)*.23)
    ctx.restore()
  }
  for(let i=0;i<24;i++){
    const a=i*tau/24
    ctx.beginPath()
    for(let j=0;j<=120;j++){
      const b=j*tau/240,z=Math.sin(b)*Math.sin(a)*.973-Math.cos(b)*.23
      if(z>=0)ctx.lineTo(138*Math.sin(b)*Math.cos(a),138*(Math.cos(b)*.973+Math.sin(b)*Math.sin(a)*.23))
    }
    ctx.lineWidth=.8;ctx.strokeStyle='#ffffff77';ctx.stroke()
  }
  ctx.restore()
  arc(138,0,tau,1.2,'#ffffff99')
  ctx.save()
  ctx.rotate(-.35)
  arc(316,0,Math.PI,1.5,'#fffd',62)
  for(const a of [.51,2.25]){
    const x=316*Math.cos(a),y=62*Math.sin(a)
    glow(x,y,32,'#fff9');glow(x,y,14,'#fff')
    ctx.beginPath();ctx.arc(x,y,5,0,tau);ctx.fillStyle='white';ctx.fill()
  }
  ctx.restore()
  ctx.translate(0,-202)
  glow(0,0,37,'#ffb85c99')
  arc(11,0,tau,1.5,'#ffcf8f')
  ctx.fillStyle='#21180f';ctx.fill()
  arc(5,0,tau,1,'#ffba61');ctx.fillStyle='#ffba61';ctx.fill()
}
new ResizeObserver(draw).observe(canvas)
