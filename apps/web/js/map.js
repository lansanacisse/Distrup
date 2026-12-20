// Pont minimal vers Leaflet, chargé seulement quand une carte est affichée.
let loading;

function loadLeaflet() {
  loading ??= new Promise((resolve, reject) => {
    const base = new URL('public/vendor/leaflet/', document.baseURI);
    const style = document.createElement('link');
    style.rel = 'stylesheet';
    style.href = new URL('leaflet.css', base);
    const script = document.createElement('script');
    script.src = new URL('leaflet.js', base);
    script.onload = () => resolve(window.L);
    script.onerror = () => {
      loading = undefined;
      reject(new Error('Leaflet indisponible'));
    };
    document.head.append(style, script);
  });
  return loading;
}

const maps = new WeakMap();

// Construit en DOM, jamais en HTML : les textes viennent de la base.
function popup({ title, text }) {
  const box = document.createElement('div');
  const strong = document.createElement('strong');
  strong.textContent = title;
  const paragraph = document.createElement('p');
  paragraph.dir = 'auto';
  paragraph.textContent = text;
  box.append(strong, paragraph);
  return box;
}

export async function show(element, json) {
  const L = await loadLeaflet();
  if (!element.isConnected) return;
  let entry = maps.get(element);
  if (!entry) {
    const map = L.map(element, { scrollWheelZoom: false });
    // Rien de gris : la carte paraît une fois ses images reçues, ou après 4 s.
    element.dataset.drawing = '';
    const reveal = () => delete element.dataset.drawing;
    setTimeout(reveal, 4000);
    L.tileLayer('https://tile.openstreetmap.org/{z}/{x}/{y}.png', {
      maxZoom: 19,
      attribution:
        '&copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a>',
    }).once('load', reveal).addTo(map);
    entry = { map, layer: L.featureGroup().addTo(map) };
    maps.set(element, entry);
  }
  entry.layer.clearLayers();
  for (const marker of JSON.parse(json)) {
    L.marker([marker.latitude, marker.longitude], {
      title: marker.title,
      alt: marker.title,
      icon: L.divIcon({ className: 'map-pin', iconSize: [26, 26], iconAnchor: [13, 26], popupAnchor: [0, -24] }),
    })
      .bindPopup(popup(marker))
      .addTo(entry.layer);
  }
  if (entry.layer.getLayers().length) {
    entry.map.fitBounds(entry.layer.getBounds(), { padding: [40, 40], maxZoom: 14 });
  } else {
    entry.map.setView([46.7, 2.5], 5);
  }
}

export function remove(element) {
  maps.get(element)?.map.remove();
  maps.delete(element);
}
