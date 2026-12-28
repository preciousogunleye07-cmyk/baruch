// Runs before the app, in plain old JavaScript, so it works on every Mac that
// Baruch supports. macOS keeps its web engine fixed to the system version:
// Big Sur's never gains newer functions, even when Safari is updated.
;(function () {
  function add(obj, name, fn) {
    if (obj && !obj[name])
      Object.defineProperty(obj, name, { value: fn, writable: true, configurable: true })
  }
  function at(i) {
    i = Math.trunc(i) || 0
    return this[i < 0 ? this.length + i : i]
  }
  var A = Array.prototype
  add(A, "at", at)
  add(String.prototype, "at", at)
  add(Object.getPrototypeOf(Int8Array.prototype), "at", at)
  add(A, "toSorted", function (compare) { return this.slice().sort(compare) })
  add(A, "toReversed", function () { return this.slice().reverse() })
  add(A, "findLastIndex", function (test, self) {
    for (var i = this.length - 1; i >= 0; i--) if (test.call(self, this[i], i, this)) return i
    return -1
  })
  add(A, "findLast", function (test, self) { return this[this.findLastIndex(test, self)] })
  add(Object, "hasOwn", function (o, key) { return Object.prototype.hasOwnProperty.call(o, key) })
  if (window.crypto)
    add(Object.getPrototypeOf(window.crypto), "randomUUID", function () {
      var b = window.crypto.getRandomValues(new Uint8Array(16))
      b[6] = (b[6] & 15) | 64
      b[8] = (b[8] & 63) | 128
      var hex = A.map.call(b, function (x) { return (x + 256).toString(16).slice(1) }).join("")
      return hex.replace(/^(.{8})(.{4})(.{4})(.{4})(.{12})$/, "$1-$2-$3-$4-$5")
    })

  // Never leave a silent blank window: if nothing was drawn, say why.
  var first = ""
  function note(message) { if (!first) first = String(message || "Unknown error") }
  window.addEventListener("error", function (e) {
    note(e.message || (e.target && (e.target.src || e.target.href) && "A file did not load: " + (e.target.src || e.target.href)))
  }, true)
  window.addEventListener("unhandledrejection", function (e) { note(e.reason && (e.reason.message || e.reason)) })
  window.addEventListener("load", function () {
    setTimeout(function () {
      var root = document.getElementById("root")
      if (!root || root.childElementCount) return
      var box = document.createElement("div")
      box.style.cssText = "font:16px/1.5 -apple-system,Segoe UI,sans-serif;padding:40px;max-width:640px;color:#222;background:#fff"
      var title = document.createElement("h1")
      title.style.fontSize = "22px"
      title.textContent = "Baruch could not start"
      var text = document.createElement("p")
      text.textContent = "Please send a screenshot of this page to whoever gave you the app."
      var detail = document.createElement("pre")
      detail.style.whiteSpace = "pre-wrap"
      detail.textContent = (first || "No error was reported") + "\n" + navigator.userAgent
      box.append(title, text, detail)
      root.appendChild(box)
    }, 4000)
  })
})()
