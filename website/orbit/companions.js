window.PublicSite.register('/orbit/companions.js', (signal) => {
  // Match the built-in Mac guide (src/ui/wisp/chat/dialogue.rs and chat.rs).
  const greetings = {
    wisp: 'Want to pick up where you left off, or try a quick puzzle?',
    kip: 'Ready for a little mission? I can find our next lesson.',
    luma: 'Let’s dive in together. How about a warm-up question?',
    byte: 'I’ve got a puzzle for you. Say “quiz me” when you’re ready.',
    puff: 'We can take this one small step at a time. What’s on your mind?',
    sol: 'Let’s brighten up your study break. Want to see how far you’ve come?',
  }
  const puzzles = [
    {
      prompt: 'A number doubles three times, starting at 2. What do you get?',
      answers: [6, 8, 16],
      correct: 16,
      hint: 'Start at 2. Write down the result each time you multiply by 2. You need three results.',
      explanation: 'Double 2 to get 4, then 8, then 16.',
      steps: [[2, '→', '?', '→', '?', '→', '?'], [2, '→', 4, '→', '?', '→', '?'], [2, '→', 4, '→', 8, '→', 16]],
    },
    {
      prompt: 'You have 8 sorted cards and rule out half each time. How many cuts leave just one card?',
      answers: [2, 3, 4],
      correct: 3,
      hint: 'One cut leaves 4 cards. How many more halvings does it take to reach 1?',
      explanation: 'Three cuts take you from 8 to 4 to 2 to 1. That’s the idea behind binary search.',
      steps: [[8, '→', '?', '→', 1], [8, '→', 4, '→', '?', '→', 1], [8, '→', 4, '→', 2, '→', 1]],
    },
    {
      prompt: 'A folder has 5 files. You copy 2 of them into the same folder with new names. How many files are there now?',
      answers: [7, 5, 3],
      correct: 7,
      hint: 'The two files have new names. Do the originals disappear when you make a copy?',
      explanation: 'Copying leaves the originals in place, so the two new files bring the total to 7.',
      steps: [[5, '→', '?'], [5, '+', 2, '=', '?'], [5, '+', 2, '=', 7]],
    },
  ]

  const main = document.querySelector('main')
  const quiz = main.querySelector('#guide-quiz')
  const roster = main.querySelector('#guides .roster')
  const title = main.querySelector('.intro h1')
  const name = document.createElement('span')
  const greeting = main.querySelector('.intro .lead')
  title.replaceChildren('Hi, I’m ', name, '.')
  greeting.setAttribute('aria-live', 'polite')
  const { reply } = window.PublicSite
  function introduce(event) {
    const choice = roster.querySelector('[aria-pressed="true"]')
    if (!choice || main.dataset.companion === choice.dataset.guide) return
    const slug = choice.dataset.guide
    name.textContent = choice.textContent.trim()
    greeting.textContent = greetings[slug]
    quiz.querySelector('.quiz-host strong').textContent = name.textContent
    quiz.querySelector('.quiz-host img').src = choice.querySelector('img').src
    if (main.dataset.companion && !document.body.classList.contains('still') && !matchMedia('(prefers-reduced-motion: reduce)').matches) {
      if (event?.detail.picked) reply(greeting.textContent)
      greeting.animate([{ opacity: 0, transform: 'translateY(5px)' }, { opacity: 1, transform: 'none' }], { duration: 220, easing: 'ease-out' })
    }
    main.dataset.companion = slug
  }
  // The persistent picker owns selection and storage, including changes from the floating guide.
  introduce()
  document.addEventListener('guide-choice', introduce, { signal })
  main.querySelector('[data-cue="0"]').addEventListener('click', () => reply(greeting.textContent), { signal })

  const prompt = quiz.querySelector('#quiz-prompt')
  const options = quiz.querySelector('.quiz-options')
  const response = quiz.querySelector('[role="status"]')
  const hint = quiz.querySelector('.quiz-hint')
  const next = quiz.querySelector('.quiz-next')
  const diagram = quiz.querySelector('.quiz-diagram')
  let index = 0
  function illustrate(stage) {
    const steps = puzzles[index].steps[stage]
    diagram.replaceChildren(...steps.map((value) => {
      const item = document.createElement('span')
      if (Number.isInteger(value)) {
        const cluster = document.createElement('span')
        cluster.className = 'quiz-cluster'
        cluster.style.setProperty('--cols', value > 4 ? 4 : Math.min(2, value))
        for (let i = 0; i < value; i++) cluster.append(document.createElement('i'))
        item.className = 'quiz-orb'
        item.append(cluster)
      } else {
        if (value === '?') item.className = 'quiz-orb unknown'
        item.textContent = value
      }
      return item
    }))
  }
  function ask() {
    const puzzle = puzzles[index]
    prompt.textContent = puzzle.prompt
    quiz.querySelector('.quiz-position').textContent = 'Puzzle ' + (index + 1) + ' of ' + puzzles.length
    response.textContent = ''
    hint.hidden = false
    next.hidden = true
    next.textContent = index === puzzles.length - 1 ? 'Play again' : 'Next puzzle'
    illustrate(0)
    options.replaceChildren(...puzzle.answers.map((answer) => {
      const option = document.createElement('button')
      option.type = 'button'
      option.textContent = answer
      option.onclick = () => {
        if (!next.hidden) return
        for (const button of options.children) {
          button.setAttribute('aria-disabled', 'true')
          button.tabIndex = -1
          if (Number(button.textContent) === puzzle.correct) button.classList.add('correct')
        }
        const right = answer === puzzle.correct
        if (!right) option.classList.add('missed')
        response.textContent = (right ? 'That’s it! ' : 'The answer is ' + puzzle.correct + '. ') + puzzle.explanation
        hint.hidden = true
        next.hidden = false
        illustrate(2)
        reply(response.textContent, right ? 3 : 1)
      }
      return option
    }))
  }
  hint.addEventListener('click', () => {
    hint.hidden = true
    options.firstElementChild.focus({ preventScroll: true })
    response.textContent = puzzles[index].hint
    illustrate(1)
    reply(response.textContent, 1)
  }, { signal })
  next.addEventListener('click', () => {
    index = (index + 1) % puzzles.length
    ask()
    reply(prompt.textContent, 1)
    prompt.focus({ preventScroll: true })
  }, { signal })
  ask()
  quiz.hidden = false
  const start = main.querySelector('a[href="#guide-quiz"]')
  start.hidden = false
  start.addEventListener('click', () => reply(prompt.textContent, 1), { signal })
})
