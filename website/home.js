(() => {
  const dialog = document.querySelector('dialog[aria-label="Desktop tour preview"]')
  const viewer = dialog.querySelector('#viewer')
  const preview = document.querySelector('#enlarge')
  const image = preview.querySelector('img')
  const steps = document.querySelectorAll('.steps button')
  steps.forEach(step => step.onclick = () => {
    steps.forEach(b => b.setAttribute('aria-pressed', b === step))
    image.src = preview.href = '/media/' + step.dataset.page + '.png'
    image.alt = 'Hall Pass desktop · ' + step.firstChild.textContent
    if (matchMedia('(max-width:800px)').matches) {
      preview.scrollIntoView({block:'center'})
    }
  })
  preview.onclick = event => {
    event.preventDefault()
    const detail = new Image()
    detail.src = image.src
    detail.alt = image.alt
    viewer.replaceChildren(detail)
    dialog.showModal()
  }
  document.querySelector('#watch').onclick = event => {
    event.preventDefault()
    const video = document.createElement('video')
    video.src = event.currentTarget.href
    video.controls = video.playsInline = true
    viewer.replaceChildren(video)
    dialog.showModal()
    video.play().catch(() => {})
  }
  dialog.onclose = () => viewer.replaceChildren()
  dialog.onclick = event => {if (event.target === dialog) dialog.close()}

  const paths = [
    ['cs','Computer Science',304], ['general','General Education',162],
    ['web','Full-Stack Development',151], ['chain','Blockchain Engineering',117],
    ['ai','Artificial Intelligence',72], ['quantum','Quantum Computing',51],
    ['agentic-engineering','Agentic Engineering',40], ['vibe-coding','Vibe Coding',22]
  ]
  const canvas = document.querySelector('#sphere')
  const ctx = canvas.getContext('2d')
  const tau = 2*Math.PI
  const {cos,sin} = Math
  const reduced = matchMedia('(prefers-reduced-motion: reduce)')
  let index = 0, tilt = 0, rotation = 0, offset = 0, frame
  const link = document.querySelector('#subject')
  function choose(n) {
    index = (n+paths.length)%paths.length
    const [path, title] = paths[index]
    link.href = '/curriculum?path=' + path
    const count = document.createElement('small')
    count.textContent = '0' + (index+1) + ' / 08'
    link.replaceChildren(count,title+' ↗')
    rotation = index*tau/8
    draw()
  }
  document.querySelectorAll('.instrument button').forEach((button,n) => {
    button.onclick = () => choose(index + (n ? 1 : -1))
  })
  function line(x,y,X,Y,stroke,width=1) {
    ctx.beginPath()
    ctx.moveTo(x,y)
    ctx.lineTo(X,Y)
    ctx.strokeStyle = stroke
    ctx.lineWidth = width
    ctx.stroke()
  }
  function dot(x,y,r,color) {
    ctx.beginPath()
    ctx.arc(x,y,r,0,tau)
    ctx.fillStyle=color
    ctx.fill()
  }
  function halo(x,y,r,ramp) {
    const grad=ctx.createRadialGradient(x,y,0,x,y,r)
    ramp.forEach(([stop,color])=>grad.addColorStop(stop,color))
    dot(x,y,r,grad)
  }
  // Draw the rear and front hemispheres separately so the globe obscures the far rails.
  function ring(r,squash,angle,front,width,marks=0,gold=false) {
    const start = front ? 0 : Math.PI
    ctx.save()
    ctx.rotate(angle)
    const metal=ctx.createLinearGradient(-r,0,r,0)
    const tones=gold ? ['#8b6033','#ffc987','#6d4317','#ffdfa0','#a6621f'] :
      ['#59595c','#d5d5d6','#6b6b70','#fff','#67676c','#363638','#f0f0f0','#777']
    tones.forEach((color,i)=>metal.addColorStop(i/(tones.length-1),color))
    ctx.beginPath()
    ctx.ellipse(0,0,r,r*squash,0,start,start+Math.PI)
    ctx.lineWidth=width
    ctx.strokeStyle=metal
    ctx.stroke()
    if(marks) for(let i=0;i<marks/2;i++){
      const a=start+tau*i/marks
      const end=r-(i%10===0?17:i%5===0?11:5)
      line((r-3)*cos(a),(r-3)*sin(a)*squash,end*cos(a),end*sin(a)*squash,metal,i%10===0?1.7:.9)
    }
    ctx.restore()
  }
  function draw() {
    const scale = Math.min(canvas.clientWidth*devicePixelRatio/800,2.5)
    if (!scale) return
    canvas.width = 800*scale
    canvas.height = 640*scale
    ctx.setTransform(scale,0,0,scale,400*scale,320*scale)
    let seed=97
    const random=()=> (seed=seed*16807%2147483647)/2147483647
    halo(0,0,320,[[0,'#77777760'],[.7,'#89898926'],[1,'#88888800']])
    for(let i=0;i<7200;i++) {
      const a=random()*tau, r=165+random()*145
      ctx.globalAlpha=random()*.55
      ctx.fillStyle='#fff'
      ctx.fillRect(cos(a)*r*1.2,sin(a)*r,.4+random(),.4+random())
    }
    ctx.globalAlpha=1
    for(const x of [-319,319]) for(const y of [-235,235]) {
      line(x-6,y,x+6,y,'#888')
      line(x,y-6,x,y+6,'#888')
    }
    ctx.setLineDash([3,7])
    line(-376,0,376,0,'#ffffff33')
    line(0,-316,0,316,'#ffffff33')
    ctx.setLineDash([])
    const sweep=-.38+tilt
    function rails(front) {
      ring(282,1,0,front,.7,200)
      ring(255,1,0,front,.8)
      ring(299,.44,1.15+tilt,front,3,160)
      ring(306,.45,-1.13+tilt,front,1)
      ring(367,.32,sweep,front,1.4)
      ring(348,.32,sweep,front,6,320)
      ring(319,.32,sweep,front,1)
      ring(376,.32,sweep,front,1,0,true)
    }
    rails(false)
    dot(0,0,180,'#101012')
    halo(-88,-80,255,[[0,'#dddddd66'],[.45,'#88888830'],[1,'#15151800']])
    for(let lat=-86;lat<=86;lat+=2){
      const phi=lat*tau/360, n=Math.round(216*cos(phi))
      for(let j=0;j<n;j++){
        const a=tau*j/n+rotation*.28+offset
        const x=cos(phi)*sin(a), z=cos(phi)*cos(a), y=sin(phi)
        if(z<0) continue
        const light=Math.max(0,-x*.5-y*.8+z*.24)
        ctx.globalAlpha=.18+.65*light+.16*random()
        dot(x*180,y*180,.6+random()*.8,'#f4f3f1')
      }
    }
    ctx.globalAlpha=1
    ctx.save()
    ctx.rotate(-.23+tilt)
    for(let j=0;j<8;j++) {
      const skew=sin((j*tau/16)+rotation*.25+offset)
      ring(180,Math.max(.005,Math.abs(skew)),Math.PI/2,true,.6)
      ring(180,Math.max(.005,Math.abs(skew)),Math.PI/2,false,.6)
    }
    ctx.restore()
    rails(true)
    for(let i=0;i<8;i++) {
      const a=tau*i/8-Math.PI/2+rotation
      const x=255*cos(a),y=255*sin(a)
      dot(x,y,7,'#161618')
      if(i===0) {
        halo(x,y,34,[[0,'#ffb34bf0'],[1,'#ffb34b00']])
        dot(x,y,10,'#ffca81')
        dot(x,y,8,'#181818')
      }
      dot(x,y,i===0?5:3,i===0?'#ffc278':'#fff')
    }
    ctx.fillStyle='#c5c5c5'
    ctx.font='14px monospace'
    ctx.fillText('0'+(index+1)+' / 08',-310,-214)
    ctx.fillText(paths[index][2]+' LESSONS',201,228)
  }
  canvas.onpointermove = event => {
    if (reduced.matches || event.pointerType !== 'mouse') return
    cancelAnimationFrame(frame)
    frame=requestAnimationFrame(()=>{
      tilt=(event.offsetY/canvas.clientHeight-.5)*.16
      offset=(event.offsetX/canvas.clientWidth-.5)*.5
      draw()
    })
  }
  new ResizeObserver(draw).observe(canvas)
  choose(0)
})()
