const $ = selector => document.querySelector(selector);
const menu = $('#toggle');
function expand(open) {
  menu.setAttribute('aria-expanded', String(open));
  $('#nav').classList.toggle('open', open);
}
menu.onclick = () => expand(menu.getAttribute('aria-expanded') !== 'true');
$('#nav').onclick = () => expand(false);
document.addEventListener('keydown', e => {
  if (e.key === 'Escape' && $('#nav').classList.contains('open')) {
    expand(false);
    menu.focus();
  }
});
const slides = [[$('#scene').src, $('#scene').alt], ...['road','pursuit'].map(name => {
  const img = $('.grid img[src="media/' + name + '.jpg"]');
  return [img.src, img.alt];
})];
let current = 0;
function move(step) {
  current = (current + step + slides.length) % slides.length;
  const scene = $('#scene');
  [scene.src, scene.alt] = slides[current];
  scene.classList.toggle('wide', current !== 0);
  $('.pager strong').textContent = '0' + (current + 1);
}
$('#next').onclick = () => move(1);
$('#prev').onclick = () => move(-1);
const viewer = $('dialog');
const holder = $('dialog div');
document.querySelectorAll('.grid button,.watch').forEach(button => {
  button.onclick = () => {
    const name = button.dataset.video;
    const item = name ? document.createElement('video') : button.querySelector('img').cloneNode();
    if (name) {
      item.controls = true;
      item.playsInline = true;
      item.src = 'media/' + name + '.mp4';
      item.setAttribute('aria-label', name + ' gameplay');
    }
    holder.replaceChildren(item);
    viewer.showModal();
    if (name) item.play().catch(() => {});
  };
});
$('#close').onclick = () => viewer.close();
viewer.onclick = event => { if (event.target === viewer) viewer.close(); };
viewer.onclose = () => holder.replaceChildren();

const application = $('#application');
application.addEventListener('submit', event => {
  event.preventDefault();
  const address = $('#recipient').textContent;
  const subject = 'Rockport | Private beta application';
  const body = Array.from(new FormData(application), ([name, value]) =>
    name + ': ' + (value.trim() || 'No answer')).join('\r\n');
  const gmail = event.submitter?.value === 'gmail';
  const url = gmail
    ? 'https://mail.google.com/mail/?' + new URLSearchParams({view:'cm', fs:'1', to:address, su:subject, body})
    : 'mailto:' + address + '?subject=' + encodeURIComponent(subject) + '&body=' + encodeURIComponent(body);
  application.querySelector('[role=status]').textContent =
    'Press Send in your draft to apply. If nothing opened, try the other email option.';
  if (gmail) window.open(url, '_blank', 'noopener,noreferrer');
  else window.location.href = url;
});
application.hidden = false;
