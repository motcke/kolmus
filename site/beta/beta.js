// shows each step's button once links.js has its address
document.querySelectorAll('[data-link]').forEach(function (a) {
  var url = BETA[a.dataset.link]
  if (!url) return
  a.href = url
  a.hidden = false
  a.nextElementSibling.hidden = true
})
