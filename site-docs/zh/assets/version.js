(function () {
  var btn = document.getElementById("rq-doc-version");
  if (!btn) return;

  var toast = null;
  var toastTimer = null;

  function showToast(message) {
    if (!toast) {
      toast = document.createElement("div");
      toast.className = "rq-toast";
      toast.setAttribute("role", "status");
      toast.setAttribute("aria-live", "polite");
      document.body.appendChild(toast);
    }
    toast.textContent = message;
    requestAnimationFrame(function () { toast.classList.add("rq-toast--show"); });
    window.clearTimeout(toastTimer);
    toastTimer = window.setTimeout(function () { toast.classList.remove("rq-toast--show"); }, 2200);
  }

  function fallbackCopy(text, message) {
    var area = document.createElement("textarea");
    area.value = text;
    area.setAttribute("readonly", "");
    area.style.position = "fixed";
    area.style.opacity = "0";
    document.body.appendChild(area);
    area.select();
    var ok = false;
    try { ok = document.execCommand("copy"); } catch (e) { ok = false; }
    document.body.removeChild(area);
    showToast(ok ? message : "复制失败，请手动选择版本号");
  }

  btn.addEventListener("click", function () {
    var text = btn.getAttribute("data-version-copy") || btn.textContent.trim();
    var message = btn.getAttribute("data-copied-message") || "文档站版本号已复制";
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(
        function () { showToast(message); },
        function () { fallbackCopy(text, message); }
      );
    } else {
      fallbackCopy(text, message);
    }
  });
})();
