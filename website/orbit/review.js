// Both examples use the same fictional submission as the local classroom pilot.
window.PublicSite.register('/orbit/review.js', (signal) => {
  const desk = document.querySelector('#review')
  if (!desk) return
  const compare = desk.querySelector('#compare-drafts')
  const revision = desk.querySelector('#alex-revision')
  const equation = revision.querySelector('strong')
  const explanation = revision.querySelector('p')
  const comments = desk.querySelectorAll('[data-review]')
  const examples = {
    steps: [equation.textContent, explanation.textContent],
    units: [
      '45 L/min × 12 min = 540 L',
      'Multiplying by minutes gives me liters. After draining 540 L and adding 160 L, I have 900 L.',
    ],
  }
  function showRevision(show) {
    revision.hidden = !show
    compare.setAttribute('aria-expanded', String(show))
    compare.querySelector('span').textContent = show ? 'Hide revision' : 'See Alex’s revision'
  }
  for (const comment of comments) {
    comment.addEventListener('click', () => {
      for (const option of comments) option.setAttribute('aria-pressed', String(option === comment))
      const [calculation, reason] = examples[comment.dataset.review]
      equation.textContent = calculation
      explanation.textContent = reason
    }, { signal })
  }
  compare.addEventListener('click', () => {
    showRevision(revision.hidden)
    compare.scrollIntoView({ block: 'nearest' })
  }, { signal })
  showRevision(false)
  desk.querySelector('.review-choices').hidden = compare.hidden = false
})
