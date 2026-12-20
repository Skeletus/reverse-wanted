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

// Set only for an authorized hosted copy matching the displayed hash.
const release = {url: '', date: ''};
if (release.url.startsWith('https://') && release.date) {
  $('#file').href = release.url;
  $('#file').hidden = false;
  $('#status').textContent = 'Released ' + release.date;
  document.querySelectorAll('a[href="#download"]').forEach(a => a.href = release.url);
}
