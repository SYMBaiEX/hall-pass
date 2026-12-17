;(() => {
  const header = document.querySelector('.topbar')
  const toggle = header.querySelector('.nav-toggle')
  const mobile = matchMedia('(max-width: 920px)')
  let current, timer, hoverOnly
  function expand(button, hovering = false) {
    clearTimeout(timer)
    if (current) {
      current.setAttribute('aria-expanded', 'false')
      current.nextElementSibling.hidden = true
    }
    current = button
    hoverOnly = hovering
    if (button) {
      button.setAttribute('aria-expanded', 'true')
      button.nextElementSibling.hidden = false
    }
  }
  function dismiss() {
    expand(null)
    toggle.setAttribute('aria-expanded', 'false')
  }
  toggle.onclick = () => {
    if (toggle.getAttribute('aria-expanded') === 'true') dismiss()
    else toggle.setAttribute('aria-expanded', 'true')
  }
  for (const group of header.querySelectorAll('.nav-set')) {
    const button = group.querySelector('button')
    group.onpointerenter = (e) => {
      if (!mobile.matches && e.pointerType === 'mouse' && !header.querySelector('.drop:focus-within'))
        expand(button, true)
    }
    group.onpointerleave = () => {
      if (!mobile.matches && current === button && !group.querySelector('.drop:focus-within'))
        timer = setTimeout(() => expand(null), 120)
    }
    button.onclick = () => expand(current === button && !hoverOnly ? null : button)
    button.onkeydown = (e) => {
      if (e.key !== 'ArrowDown') return
      e.preventDefault()
      expand(button)
      group.querySelector('a').focus()
    }
  }
  header.addEventListener('click', (e) => {
    if (e.target.closest('a')) dismiss()
  })
  document.addEventListener('pointerdown', (e) => {
    if (!header.contains(e.target)) dismiss()
  })
  document.addEventListener('focusin', (e) => {
    if (!header.contains(e.target)) dismiss()
    else if (current && !current.parentElement.contains(e.target)) expand(null)
  })
  document.addEventListener('keydown', (e) => {
    if (e.key !== 'Escape') return
    if (current) {
      current.focus()
      expand(null)
    } else if (toggle.getAttribute('aria-expanded') === 'true') {
      dismiss()
      toggle.focus()
    }
  })
  mobile.onchange = dismiss
})()
