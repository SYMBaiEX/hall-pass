// Keep the complete guide readable without scripting and when printed.
window.PublicSite.register('/orbit/manual.js', (signal) => {
  const article = document.querySelector('.reading, [data-plan-guide]')
  if (!article) return

  function desktopPlatform() {
    const hints = navigator.userAgentData
    const agent = navigator.userAgent
    if (hints?.mobile || /Android|Mobile|Tablet|CrOS/i.test(agent)) return null
    if (hints?.platform === 'Windows') return 'windows'
    if (hints?.platform === 'Linux' && hints.mobile === false) return 'linux'
    if (hints?.platform) return null
    // Older browsers expose a coarse legacy platform string. Exclude mobile
    // and ChromeOS above; the Linux package still lists its supported architecture.
    if (/^Win(32|64)$/.test(navigator.platform)) return 'windows'
    if (/^Linux (x86_64|i[3-6]86|aarch64)$/.test(navigator.platform) &&
        /\b(?:X11|Linux)\b/.test(agent)) return 'linux'
    return null
  }

  for (const group of article.querySelectorAll('[data-switch]')) {
    const panels = [...group.querySelectorAll(':scope > [data-label]')]
    const platform = group.hasAttribute('data-desktop-platform') ? desktopPlatform() : null
    const initial = panels.find(panel => panel.id === platform) || panels[0]
    const bar = document.createElement('div')
    bar.className = 'instrument-head'
    bar.textContent = group.dataset.switch
    const choices = document.createElement('div')
    choices.className = 'segments'
    choices.setAttribute('role', 'group')
    choices.setAttribute('aria-label', group.dataset.switch)
    bar.append(choices)
    group.prepend(bar)

    function choose(panel) {
      panels.forEach((item, i) => {
        item.hidden = item !== panel
        choices.children[i].setAttribute('aria-pressed', String(item === panel))
      })
    }
    panels.forEach((panel, i) => {
      const button = document.createElement('button')
      button.textContent = panel.dataset.label
      button.setAttribute('aria-controls', panel.id)
      button.onclick = () => {
        choose(panel)
        history.replaceState(history.state, '', '#' + panel.id)
      }
      button.onkeydown = (e) => {
        const index = { ArrowLeft: i - 1, ArrowRight: i + 1, Home: 0, End: panels.length - 1 }[e.key]
        if (index === undefined) return
        e.preventDefault()
        const next = choices.children[(panels.length + index) % panels.length]
        next.focus()
        next.click()
      }
      choices.append(button)
    })
    function followLink() {
      const anchor = document.getElementById(location.hash.slice(1))
      const panel = panels.find((item) => item.contains(anchor))
      if (panel) {
        choose(panel)
        if (anchor !== panel) anchor.scrollIntoView()
        else group.scrollIntoView()
      } else if (!location.hash) choose(initial)
    }
    choose(panels[0])
    followLink()
    window.addEventListener('hashchange', followLink, { signal })
  }

  const filter = article.querySelector('.question-filter')
  if (filter) {
    const input = filter.querySelector('input')
    const feedback = filter.querySelector('output')
    const empty = article.querySelector('#no-answers')
    const questions = [...article.querySelectorAll('.questions details')]
    const initial = questions.map((item) => item.open)
    function search() {
      const terms = input.value.toLowerCase().split(/\s+/).filter(Boolean)
      let count = 0
      questions.forEach((item, i) => {
        const text = item.textContent.toLowerCase()
        item.hidden = !terms.every((term) => text.includes(term))
        if (!item.hidden) count++
        item.open = terms.length ? !item.hidden : initial[i]
      })
      empty.hidden = count > 0
      feedback.value = count + ' / ' + questions.length
    }
    filter.hidden = false
    input.oninput = search
    empty.querySelector('button').onclick = () => {
      input.value = ''
      search()
      input.focus()
    }
    search()
  }

  const readings = article.querySelector('#readings')
  if (readings) {
    const example = readings.closest('.intervals')
    const ruler = example.querySelector('.ruler')
    const output = example.querySelector('output')
    example.hidden = false
    readings.oninput = () => {
      const gaps = readings.valueAsNumber - 1
      output.value =
        readings.value + ' readings · ' + gaps + (gaps === 1 ? ' gap' : ' gaps') + ' · ' + gaps * 5 + ' min'
      ruler.replaceChildren(
        ...Array.from({ length: gaps + 1 }, (_, i) => {
          const mark = document.createElement('span')
          mark.textContent = i * 5
          return mark
        }),
      )
    }
    readings.oninput()
  }

  const list = article.querySelector('.module-list')
  if (list) {
    for (const [i, item] of [...list.children].entries()) {
      const check = document.createElement('input')
      check.type = 'checkbox'
      check.setAttribute('aria-label', 'Mark step ' + (i + 1) + ' complete')
      check.setAttribute('aria-describedby', 'module-step-' + i)
      const text = document.createElement('div')
      text.id = 'module-step-' + i
      text.append(...item.childNodes)
      item.append(check, text)
    }
    list.classList.add('checkable')
  }
})
