// Prévient avant de perdre une saisie non enregistrée.
const QUESTION = 'Quitter sans enregistrer ? Vos modifications seront perdues.';
let unsaved = false;

export function set_unsaved(value) {
  unsaved = value;
}

// Fermeture de l'onglet, rechargement, retour au site public.
window.addEventListener('beforeunload', (event) => {
  if (unsaved) event.preventDefault();
});

// Liens de l'administration et déconnexion, avant que l'application n'agisse.
document.addEventListener('click', (event) => {
  if (!unsaved || event.button || event.ctrlKey || event.metaKey || event.shiftKey) return;
  const target = event.target.closest?.('a[href], [data-leaves]');
  if (!target || target.target === '_blank' || target.rel?.includes('external')) return;
  if (confirm(QUESTION)) return;
  event.preventDefault();
  event.stopImmediatePropagation();
}, true);

// Bouton Retour, là où le navigateur permet de l'arrêter.
window.navigation?.addEventListener('navigate', (event) => {
  if (unsaved && event.navigationType === 'traverse' && event.cancelable && !confirm(QUESTION)) event.preventDefault();
});
