window.PublicSite.register('/desktop.js', (signal) => {
  const buttons = document.querySelectorAll('.mac-preview button')
  const link = document.querySelector('.mac-preview a')
  const image = link.querySelector('img')
  buttons.forEach(button => button.onclick = () => {
    buttons.forEach(b => b.setAttribute('aria-pressed',b === button))
    link.href = image.src = '/showcase/' + button.dataset.image + '.png'
    image.alt = 'Hall Pass for Mac · ' + button.textContent
  })

  document.querySelectorAll('.snippet').forEach(panel => {
    const code = panel.querySelector('code')
    const button = document.createElement('button')
    button.textContent = 'Copy'
    button.setAttribute('aria-live','polite')
    const label = panel.closest('li,section').querySelector('h3').textContent
    button.title = 'Copy · ' + label
    let timer
    button.onclick = async () => {
      clearTimeout(timer)
      try {
        await navigator.clipboard.writeText(code.textContent)
        button.textContent = 'Copied ✓'
      } catch {
        const selection = window.getSelection()
        selection.selectAllChildren(code)
        button.textContent = 'Press ⌘ C'
      }
      timer = setTimeout(() => button.textContent = 'Copy',2500)
    }
    panel.append(button)
  })
})
