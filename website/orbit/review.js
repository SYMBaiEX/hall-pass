// A rehearsal using fictional work. No submission, storage or connection to the local pilot.
window.PublicSite.register('/orbit/review.js', (signal) => {
  const desk = document.querySelector('#review')
  if (!desk) return
  const compare = desk.querySelector('#compare-drafts')
  const revision = desk.querySelector('#alex-revision')
  const feedback = desk.querySelector('#review-feedback')
  const topics = [...desk.querySelectorAll('[data-review]')]
  const steps = {
    question: feedback.textContent,
    answer: revision.querySelector('strong').textContent,
    explanation: revision.querySelector('p').textContent,
  }
  const units = {
    question: 'The pump rate is in liters per minute. How do you turn that into liters?',
    answer: '45 L/min × 12 min = 540 L',
    explanation:
      'The minutes cancel. I subtract 540 liters from 1,280, then add 160 liters to get 900 liters.',
  }
  for (const topic of topics) {
    topic.addEventListener('click', () => {
      const example = topic.dataset.review === 'steps' ? steps : units
      for (const button of topics) button.setAttribute('aria-pressed', String(button === topic))
      feedback.textContent = example.question
      revision.querySelector('strong').textContent = example.answer
      revision.querySelector('p').textContent = example.explanation
    })
  }
  compare.addEventListener('click', () => {
    revision.hidden = !revision.hidden
    if (!revision.hidden) compare.scrollIntoView({ block: 'nearest' })
    compare.setAttribute('aria-expanded', String(!revision.hidden))
    compare.querySelector('span').textContent = revision.hidden ? 'Compare drafts' : 'Hide revision'
  })
})
