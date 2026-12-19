const one = selector => document.querySelector(selector);
const menu = one('.menu');
menu.onclick = () => menu.ariaExpanded = String(menu.ariaExpanded !== 'true');
one('#links').onclick = () => menu.ariaExpanded = 'false';
document.addEventListener('keydown', event => {
  if (event.key === 'Escape' && menu.ariaExpanded === 'true') {
    menu.ariaExpanded = 'false';
    menu.focus();
  }
});

const dialog = one('dialog');
const video = one('video');
const names = {};
for (const card of document.querySelectorAll('.card')) {
  names[card.dataset.actor] = card.querySelector('b').textContent;
  card.dataset.talk = card.dataset.film;
}
const modes = document.querySelectorAll('[data-mode]');
function chooseMode(mode) {
  for (const button of modes) button.ariaPressed = String(button.dataset.mode === mode);
  for (const card of document.querySelectorAll('.card')) {
    const {actor, talk} = card.dataset;
    card.dataset.film = mode === 'talk' ? talk : actor + '-silent';
    card.ariaLabel = 'Play ' + names[actor] + (mode === 'talk' ? ' speaking' : ' reacting silently');
  }
}
for (const button of modes) button.onclick = () => chooseMode(button.dataset.mode);
chooseMode('talk');

for (const button of document.querySelectorAll('[data-film]')) {
  button.onclick = () => {
    const film = button.dataset.film;
    const [actor, take] = film.split('-');
    one('#film-title').textContent = names[actor] + ' · ' + (take === 'happy' ? 'enthusiastic' : take);
    one('#line').textContent = take === 'silent' ? 'A silent performance · 12 seconds'
      : actor === 'krampus' ? '“I checked the list twice. You’re on it three times. That’s impressive.”'
      : '“Well, that changes everything. Shall we try it again?”';
    video.src = one('#movie-link').href = 'gallery/' + film + '.mp4';
    dialog.showModal();
    video.play().catch(() => {}); // Native controls remain available if playback needs another tap.
  };
}
one('#close').onclick = () => dialog.close();
dialog.onclick = event => {
  const box = dialog.getBoundingClientRect();
  if (event.target === dialog && (event.clientX < box.left || event.clientX > box.right ||
      event.clientY < box.top || event.clientY > box.bottom)) dialog.close();
};
dialog.onclose = () => {
  video.pause();
  video.removeAttribute('src');
  video.load();
};

const choices = [...document.querySelectorAll('.choices select')];
let revision = 0;
async function updatePose() {
  const current = ++revision;
  const stem = 'poses/' + choices.map(select => select.value.toLowerCase()).join('-');
  one('#pose').src = stem + '.png';
  one('#pose').alt = choices.map(select => select.selectedOptions[0].text).join(', ');
  one('#download').href = stem + '.ps';
  const example = one('#example');
  example.textContent = '';
  try {
    const response = await fetch(stem + '.ps');
    if (!response.ok) throw new Error();
    const text = await response.text();
    if (current === revision) example.textContent = text.trimEnd();
  } catch {
    if (current === revision) example.textContent = '% Preview unavailable. Use Download pose.';
  }
}
choices.forEach(select => select.onchange = updatePose);
updatePose();

for (const code of document.querySelectorAll('pre > code')) {
  const button = document.createElement('button');
  button.textContent = 'Copy';
  button.setAttribute('aria-live', 'polite');
  button.onclick = async () => {
    if (!code.textContent) return;
    try {
      await navigator.clipboard.writeText(code.textContent);
      button.textContent = 'Copied';
    } catch {
      window.getSelection().selectAllChildren(code);
      button.textContent = 'Selected';
    }
    setTimeout(() => button.textContent = 'Copy', 1600);
  };
  code.after(button);
}
