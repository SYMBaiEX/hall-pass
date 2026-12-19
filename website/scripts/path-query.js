// Bundled into both catalogs. Search short alphanumeric terms as words so “AI” can find
// an AI course without also matching “training” or “blockchain”. Keep punctuation in “C#”.
function hpPathQuery(input) {
  const normalize = text => text.trim().toLowerCase().replace(/\s+/g, ' ')
  const query = normalize(input)
  const words = query.split(' ')
  const topics = { general:'math', cs:'logic', ai:'ai', web:'coding' }
  return {
    query,
    exact: (slug, title) => !!query && (slug === query || normalize(title) === query || topics[slug] === query),
    matches(text) {
      if (!query) return true
      const value = normalize(text)
      const tokens = value.split(/[^\p{L}\p{N}]+/u)
      return words.every(word => /^[\p{L}\p{N}]{1,2}$/u.test(word) ? tokens.includes(word) : value.includes(word))
    },
  }
}
