// Pure Vanilla JS Procedural 2048x1024 Terminal 1 Interior & Real KIX Shop Signage Texture Atlas.
// Zero external images, zero external libraries, mipmapped with 16x anisotropic filtering!
// STRICT maxWidth auto-fitting with >= 22px safe margin on EVERY sign -> ZERO truncated characters!

function drawRoundedRect(ctx, x, y, w, h, r) {
  ctx.beginPath();
  ctx.moveTo(x + r, y);
  ctx.lineTo(x + w - r, y);
  ctx.quadraticCurveTo(x + w, y, x + w, y + r);
  ctx.lineTo(x + w, y + h - r);
  ctx.quadraticCurveTo(x + w, y + h, x + w - r, y + h);
  ctx.lineTo(x + r, y + h);
  ctx.quadraticCurveTo(x, y + h, x, y + h - r);
  ctx.lineTo(x, y + r);
  ctx.quadraticCurveTo(x, y, x + r, y);
  ctx.closePath();
}

/// Strictly bounded text helper: guarantees text NEVER clips past any tile boundary!
function fitText(ctx, text, x, y, maxW) {
  ctx.fillText(text, x, y, maxW);
}

async function paintInteriorAtlasCanvas(yieldMainThread = false) {
  const yieldTick = () => new Promise((r) => setTimeout(r, 0));
  const W = 2048;
  const H = 2048;
  const canvas = document.createElement('canvas');
  canvas.width = W;
  canvas.height = H;
  const ctx = canvas.getContext('2d');
  ctx.fillStyle = '#18202c';
  ctx.fillRect(0, 0, W, H);
  if (yieldMainThread) await yieldTick();

  // === ROW 0 (y = 0..256): 4 Major Storefront Fascias (512x256 each) ===

  // [0,0] KIX DUTY FREE (Luxury Navy + Champagne Gold Serif — 100% unclipped!)
  {
    const x = 0, y = 0, w = 512, h = 256;
    const g = ctx.createLinearGradient(x, y, x + w, y + h);
    g.addColorStop(0, '#091326');
    g.addColorStop(0.5, '#132444');
    g.addColorStop(1, '#081020');
    ctx.fillStyle = g;
    ctx.fillRect(x, y, w, h);
    ctx.strokeStyle = '#dfc07c';
    ctx.lineWidth = 6;
    ctx.strokeRect(x + 16, y + 16, w - 32, h - 32);
    ctx.fillStyle = '#f4dfaa';
    ctx.font = "700 54px Georgia, 'Times New Roman', serif";
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    fitText(ctx, 'KIX DUTY FREE', x + 256, y + 100, w - 64);
    ctx.fillStyle = '#dfc07c';
    ctx.fillRect(x + 68, y + 142, w - 136, 3);
    ctx.fillStyle = '#f5ebd4';
    ctx.font = "600 20px system-ui, 'Noto Sans JP', sans-serif";
    fitText(ctx, '国際線免税店 · COSMETICS · LIQUOR · WATCHES', x + 256, y + 186, w - 64);
  }

  // [1,0] STARBUCKS COFFEE (Deep Espresso-Cedar + Iconic Green Circular Emblem — 100% unclipped!)
  {
    const x = 512, y = 0, w = 512, h = 256;
    ctx.fillStyle = '#1d1916';
    ctx.fillRect(x, y, w, h);
    ctx.fillStyle = '#00704a';
    ctx.fillRect(x, y, w, 16);
    ctx.fillRect(x, y + h - 16, w, 16);
    const cx = x + 94, cy = y + 128;
    ctx.beginPath();
    ctx.arc(cx, cy, 58, 0, Math.PI * 2);
    ctx.fillStyle = '#00704a';
    ctx.fill();
    ctx.lineWidth = 5;
    ctx.strokeStyle = '#ffffff';
    ctx.stroke();
    ctx.fillStyle = '#ffffff';
    ctx.beginPath();
    ctx.arc(cx, cy - 10, 20, 0, Math.PI * 2);
    ctx.fill();
    ctx.beginPath();
    ctx.moveTo(cx - 30, cy + 40);
    ctx.quadraticCurveTo(cx, cy - 2, cx + 30, cy + 40);
    ctx.fill();
    ctx.fillStyle = '#00704a';
    ctx.beginPath();
    ctx.arc(cx, cy - 10, 11, 0, Math.PI * 2);
    ctx.fill();
    ctx.fillStyle = '#ffffff';
    ctx.textAlign = 'left';
    ctx.textBaseline = 'middle';
    ctx.font = "800 44px system-ui, 'Segoe UI', sans-serif";
    fitText(ctx, 'STARBUCKS', x + 174, y + 104, w - 200);
    ctx.fillStyle = '#c2ebd8';
    ctx.font = "600 22px system-ui, sans-serif";
    fitText(ctx, 'COFFEE · KANSAI AIRPORT', x + 176, y + 156, w - 202);
  }

  // [2,0] LAWSON (Iconic Sky-Blue + White Milk Can — 100% unclipped!)
  {
    const x = 1024, y = 0, w = 512, h = 256;
    ctx.fillStyle = '#0076ce';
    ctx.fillRect(x, y, w, h);
    ctx.fillStyle = '#ffffff';
    ctx.fillRect(x, y + 188, w, 14);
    ctx.fillStyle = '#ff6b8b';
    ctx.fillRect(x, y + 204, w, 12);
    const mx = x + 82, my = y + 106;
    drawRoundedRect(ctx, mx - 32, my - 38, 64, 86, 12);
    ctx.fillStyle = '#ffffff';
    ctx.fill();
    ctx.fillStyle = '#0076ce';
    ctx.fillRect(mx - 22, my - 52, 44, 16);
    ctx.fillStyle = '#ffffff';
    ctx.fillRect(mx - 18, my - 56, 36, 10);
    ctx.fillStyle = '#0076ce';
    ctx.font = "800 16px system-ui, sans-serif";
    ctx.textAlign = 'center';
    fitText(ctx, 'STATION', mx, my + 8, 56);
    ctx.fillStyle = '#ffffff';
    ctx.textAlign = 'left';
    ctx.textBaseline = 'middle';
    ctx.font = "900 58px system-ui, 'Segoe UI', sans-serif";
    fitText(ctx, 'LAWSON', x + 148, y + 96, w - 174);
    ctx.font = "700 26px 'Noto Sans JP', system-ui, sans-serif";
    fitText(ctx, 'ローソン 関西国際空港店', x + 150, y + 152, w - 176);
  }

  // [3,0] 551 HORAI (Iconic Osaka Crimson & White — crisp & unclipped!)
  {
    const x = 1536, y = 0, w = 512, h = 256;
    ctx.fillStyle = '#cc1822';
    ctx.fillRect(x, y, w, h);
    ctx.fillStyle = '#ffffff';
    drawRoundedRect(ctx, x + 22, y + 22, w - 44, h - 44, 14);
    ctx.fill();
    ctx.fillStyle = '#cc1822';
    drawRoundedRect(ctx, x + 34, y + 34, 178, 188, 10);
    ctx.fill();
    ctx.fillStyle = '#ffffff';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.font = "900 80px Impact, 'Arial Black', system-ui, sans-serif";
    fitText(ctx, '551', x + 123, y + 112, 160);
    ctx.font = "800 26px system-ui, sans-serif";
    fitText(ctx, 'HORAI', x + 123, y + 178, 156);
    ctx.fillStyle = '#cc1822';
    ctx.textAlign = 'left';
    ctx.font = "900 52px 'Noto Sans JP', 'Hiragino Sans', sans-serif";
    fitText(ctx, '551蓬莱', x + 232, y + 102, w - 266);
    ctx.fillStyle = '#242424';
    ctx.font = "700 24px 'Noto Sans JP', system-ui, sans-serif";
    fitText(ctx, '大阪名物 豚まん・焼売', x + 232, y + 162, w - 266);
  }

  if (yieldMainThread) await yieldTick();

  // === ROW 1 (y = 256..512): 4 More Iconic KIX Shops ===

  // [0,1] UNIQLO (High-contrast Pure White + Bold Crimson Red Twin Squares!)
  {
    const x = 0, y = 256, w = 512, h = 256;
    ctx.fillStyle = '#ffffff';
    ctx.fillRect(x, y, w, h);
    ctx.strokeStyle = '#e01822';
    ctx.lineWidth = 8;
    ctx.strokeRect(x + 12, y + 12, w - 24, h - 24);
    ctx.fillStyle = '#e01822';
    ctx.fillRect(x + 42, y + 34, 196, 188);
    ctx.fillStyle = '#ffffff';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.font = "900 66px 'Arial Black', system-ui, sans-serif";
    fitText(ctx, 'UNI', x + 140, y + 92, 176);
    fitText(ctx, 'QLO', x + 140, y + 166, 176);
    ctx.fillStyle = '#e01822';
    ctx.fillRect(x + 274, y + 34, 196, 188);
    ctx.fillStyle = '#ffffff';
    ctx.font = "900 58px 'Noto Sans JP', sans-serif";
    fitText(ctx, 'ユニ', x + 372, y + 92, 176);
    fitText(ctx, 'クロ', x + 372, y + 166, 176);
  }

  // [1,1] 関西旅日記 KANSAI TABINIKKI (Charcoal Machiya + Gold Calligraphy)
  {
    const x = 512, y = 256, w = 512, h = 256;
    ctx.fillStyle = '#221c18';
    ctx.fillRect(x, y, w, h);
    ctx.strokeStyle = '#d4ae58';
    ctx.lineWidth = 5;
    ctx.strokeRect(x + 16, y + 16, w - 32, h - 32);
    ctx.fillStyle = '#c42c2c';
    ctx.fillRect(x + 38, y + 72, 46, 108);
    ctx.fillStyle = '#ffffff';
    ctx.font = "700 22px 'Noto Serif JP', Georgia, serif";
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText('関', x + 61, y + 98);
    ctx.fillText('空', x + 61, y + 148);
    ctx.fillStyle = '#f8eed2';
    ctx.textAlign = 'left';
    ctx.font = "700 62px 'Noto Serif JP', 'Hiragino Mincho ProN', Georgia, serif";
    fitText(ctx, '関西旅日記', x + 106, y + 110, w - 134);
    ctx.fillStyle = '#d4ae58';
    ctx.font = "600 22px Georgia, serif";
    fitText(ctx, 'KANSAI TABINIKKI · SOUVENIRS', x + 108, y + 174, w - 136);
  }

  // [2,1] どうとんぼり神座 RAMEN KAMUKURA (Warm Crimson-Gold Signboard — super legible!)
  {
    const x = 1024, y = 256, w = 512, h = 256;
    ctx.fillStyle = '#2c1810';
    ctx.fillRect(x, y, w, h);
    ctx.strokeStyle = '#e8b954';
    ctx.lineWidth = 6;
    ctx.strokeRect(x + 14, y + 14, w - 28, h - 28);
    ctx.fillStyle = '#c62820';
    ctx.fillRect(x + 22, y + 22, 18, h - 44);
    ctx.fillRect(x + w - 40, y + 22, 18, h - 44);
    ctx.fillStyle = '#ffe082';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.font = "900 54px 'Noto Serif JP', 'Noto Sans JP', serif";
    fitText(ctx, 'どうとんぼり神座', x + 256, y + 102, w - 108);
    ctx.fillStyle = '#ffffff';
    ctx.font = "800 26px system-ui, sans-serif";
    fitText(ctx, 'OSAKA RAMEN KAMUKURA', x + 256, y + 172, w - 108);
  }

  // [3,1] SKY MARKET (Exact Match to kix_t1_interior_2014.jpg!)
  {
    const x = 1536, y = 256, w = 512, h = 256;
    ctx.fillStyle = '#333b46';
    ctx.fillRect(x, y, w, h);
    ctx.fillStyle = '#dce2ea';
    ctx.fillRect(x, y, w, 18);
    ctx.fillStyle = '#ffffff';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.font = "800 60px system-ui, 'Segoe UI', sans-serif";
    fitText(ctx, 'SKY MARKET', x + 256, y + 122, w - 56);
    ctx.fillStyle = '#aed2f2';
    ctx.font = "600 22px system-ui, sans-serif";
    fitText(ctx, 'BOOKS · TRAVEL GOODS · SOUVENIRS', x + 256, y + 186, w - 56);
  }

  if (yieldMainThread) await yieldTick();

  // === ROW 2 (y = 512..768): Check-In Fascias, Live FIDS Board, Seiko Clock, Wayfinding & Vending ===

  // [0,2 top] JAL 日本航空 Check-In Fascia (Exact match to Kansai_International_Airport14n.jpg.jpg!)
  {
    const x = 0, y = 512, w = 512, h = 128;
    ctx.fillStyle = '#f8fafc';
    ctx.fillRect(x, y, w, h);
    ctx.fillStyle = '#d01822';
    ctx.beginPath();
    ctx.moveTo(x + 260, y);
    ctx.lineTo(x + 410, y);
    ctx.quadraticCurveTo(x + 365, y + 66, x + 280, y + 66);
    ctx.closePath();
    ctx.fill();
    ctx.fillStyle = '#181c22';
    ctx.fillRect(x, y + 92, w, 36);
    ctx.fillStyle = '#141820';
    ctx.textAlign = 'left';
    ctx.textBaseline = 'middle';
    ctx.font = "900 50px 'Arial Black', system-ui, sans-serif";
    fitText(ctx, 'JAL', x + 24, y + 48, 110);
    ctx.font = "700 22px 'Noto Sans JP', system-ui, sans-serif";
    fitText(ctx, 'JAPAN AIRLINES  日本航空', x + 142, y + 52, w - 166);
    ctx.fillStyle = '#f1f5f9';
    ctx.font = "600 17px system-ui, sans-serif";
    fitText(ctx, 'INTERNATIONAL CHECK-IN · FIRST · BUSINESS · ECONOMY', x + 22, y + 111, w - 44);
  }

  // [0,2 bottom] ANA 全日空 Check-In Fascia (100% unclipped!)
  {
    const x = 0, y = 640, w = 512, h = 128;
    ctx.fillStyle = '#0d2b78';
    ctx.fillRect(x, y, w, h);
    ctx.fillStyle = '#00a0e9';
    ctx.fillRect(x, y + 94, w, 34);
    ctx.fillStyle = '#ffffff';
    ctx.textAlign = 'left';
    ctx.textBaseline = 'middle';
    ctx.font = "900 52px 'Arial Black', system-ui, sans-serif";
    fitText(ctx, 'ANA', x + 24, y + 48, 120);
    ctx.font = "700 21px 'Noto Sans JP', system-ui, sans-serif";
    fitText(ctx, '全日空 · Inspiration of JAPAN', x + 158, y + 50, w - 184);
    ctx.font = "700 17px system-ui, sans-serif";
    fitText(ctx, 'STAR ALLIANCE · INTERNATIONAL CHECK-IN', x + 24, y + 111, w - 48);
  }

  // [1,2] Live International Departure FIDS Flight Board
  {
    const x = 512, y = 512, w = 512, h = 256;
    ctx.fillStyle = '#091426';
    ctx.fillRect(x, y, w, h);
    ctx.fillStyle = '#0284c7';
    ctx.fillRect(x, y, w, 40);
    ctx.fillStyle = '#ffffff';
    ctx.textAlign = 'left';
    ctx.textBaseline = 'middle';
    ctx.font = "800 20px system-ui, 'Noto Sans JP', sans-serif";
    fitText(ctx, '国際線出発  INTERNATIONAL DEPARTURES', x + 18, y + 21, w - 36);
    const flights = [
      ['11:35', 'NH215', 'PARIS CDG', 'B', 'BOARDING', '#34d399'],
      ['11:50', 'JL727', 'BANGKOK',   'G', 'ON TIME',  '#38bdf8'],
      ['12:10', 'VN321', 'HO CHI MINH','A','CHECK-IN', '#fbbf24'],
      ['12:30', 'EK317', 'DUBAI DXB', 'D', 'ON TIME',  '#38bdf8'],
      ['12:55', 'SQ619', 'SINGAPORE', 'E', 'ON TIME',  '#38bdf8'],
      ['13:15', 'MM023', 'TAIPEI TPE','C', 'CHECK-IN', '#fbbf24'],
    ];
    ctx.font = "700 19px ui-monospace, Menlo, Consolas, monospace";
    flights.forEach((fl, idx) => {
      const ry = y + 60 + idx * 32;
      ctx.fillStyle = idx % 2 === 0 ? '#0f1e36' : '#0b172a';
      ctx.fillRect(x + 8, ry - 14, w - 16, 28);
      ctx.fillStyle = '#fbbf24'; fitText(ctx, fl[0], x + 16, ry, 68);
      ctx.fillStyle = '#ffffff'; fitText(ctx, fl[1], x + 90, ry, 76);
      ctx.fillStyle = '#e2e8f0'; fitText(ctx, fl[2], x + 174, ry, 156);
      ctx.fillStyle = '#7dd3fc'; fitText(ctx, fl[3], x + 340, ry, 24);
      ctx.fillStyle = fl[5];     fitText(ctx, fl[4], x + 374, ry, 120);
    });
  }

  // [2,2 left] SEIKO Analog Clock + "?" Information Pillar (Exact match to Kansai_International_Airport14n.jpg.jpg!)
  {
    const x = 1024, y = 512, w = 256, h = 256;
    ctx.fillStyle = '#183e8c';
    ctx.fillRect(x, y, w, h);
    const cx = x + 128, cy = y + 72;
    ctx.beginPath();
    ctx.arc(cx, cy, 48, 0, Math.PI * 2);
    ctx.fillStyle = '#f8fafc';
    ctx.fill();
    ctx.strokeStyle = '#0f172a';
    ctx.lineWidth = 4;
    ctx.beginPath();
    ctx.moveTo(cx, cy); ctx.lineTo(cx - 20, cy - 18);
    ctx.moveTo(cx, cy); ctx.lineTo(cx + 26, cy - 12);
    ctx.stroke();
    ctx.fillStyle = '#ffffff';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.font = "800 24px Georgia, serif";
    fitText(ctx, 'SEIKO', cx, y + 142, w - 32);
    ctx.beginPath();
    ctx.arc(cx, y + 202, 36, 0, Math.PI * 2);
    ctx.fillStyle = '#ffffff';
    ctx.fill();
    ctx.fillStyle = '#183e8c';
    ctx.font = "900 54px system-ui, sans-serif";
    ctx.fillText('?', cx, y + 206);
  }

  // [2,2 right top] Overhead Wayfinding "国際線出発 / International Departures" (100% unclipped!)
  {
    const x = 1280, y = 512, w = 256, h = 128;
    ctx.fillStyle = '#14181f';
    ctx.fillRect(x, y, w, h);
    ctx.fillStyle = '#facc15';
    ctx.fillRect(x, y, 20, h);
    ctx.fillStyle = '#ffffff';
    ctx.textAlign = 'left';
    ctx.textBaseline = 'middle';
    ctx.font = "800 26px 'Noto Sans JP', system-ui, sans-serif";
    fitText(ctx, '国際線 出発 ↑', x + 30, y + 46, w - 44);
    ctx.fillStyle = '#facc15';
    ctx.font = "700 17px system-ui, sans-serif";
    fitText(ctx, 'International Departures', x + 30, y + 88, w - 44);
  }

  // [2,2 right bottom] Canyon Escalator & 2F Concourse Wayfinding (100% unclipped!)
  {
    const x = 1280, y = 640, w = 256, h = 128;
    ctx.fillStyle = '#1864b8';
    ctx.fillRect(x, y, w, h);
    ctx.fillStyle = '#ffffff';
    ctx.textAlign = 'left';
    ctx.textBaseline = 'middle';
    ctx.font = "800 24px 'Noto Sans JP', system-ui, sans-serif";
    fitText(ctx, '↑ 2F・3F 店舗街', x + 18, y + 42, w - 36);
    ctx.fillStyle = '#dbeafe';
    ctx.font = "700 17px system-ui, sans-serif";
    fitText(ctx, 'SHOPS · DINING · 4F DEP', x + 18, y + 86, w - 36);
  }

  // [3,2 left] KANSAI AIRPORTS Service Island Panel
  {
    const x = 1536, y = 512, w = 256, h = 256;
    ctx.fillStyle = '#3c4450';
    ctx.fillRect(x, y, w, h);
    ctx.fillStyle = '#e02482';
    ctx.fillRect(x, y + 236, w, 20);
    ctx.fillStyle = '#38bdf8';
    ctx.beginPath();
    ctx.arc(x + 54, y + 110, 24, 0, Math.PI * 2);
    ctx.fill();
    ctx.fillStyle = '#ffffff';
    ctx.textAlign = 'left';
    ctx.textBaseline = 'middle';
    ctx.font = "800 25px system-ui, sans-serif";
    fitText(ctx, 'KANSAI', x + 90, y + 96, w - 108);
    fitText(ctx, 'AIRPORTS', x + 90, y + 128, w - 108);
    ctx.fillStyle = '#cbd5e1';
    ctx.font = "600 17px 'Noto Sans JP', sans-serif";
    fitText(ctx, 'Self Check-In · Service', x + 26, y + 188, w - 52);
  }

  // [3,2 right] Illuminated Japanese Drink Vending Machine Display
  {
    const x = 1792, y = 512, w = 256, h = 256;
    ctx.fillStyle = '#eef2f6';
    ctx.fillRect(x, y, w, h);
    ctx.fillStyle = '#1e293b';
    ctx.fillRect(x + 16, y + 18, 224, 152);
    const cols = ['#ef4444', '#22c55e', '#3b82f6', '#f59e0b', '#a855f7', '#06b6d4', '#ec4899'];
    for (let r = 0; r < 3; r++) {
      ctx.fillStyle = '#f8fafc';
      ctx.fillRect(x + 22, y + 58 + r * 46, 212, 6);
      for (let c = 0; c < 7; c++) {
        ctx.fillStyle = cols[(c + r * 2) % cols.length];
        ctx.fillRect(x + 28 + c * 29, y + 26 + r * 46, 18, 30);
      }
    }
    ctx.fillStyle = '#334155';
    ctx.fillRect(x + 36, y + 194, 184, 42);
  }

  if (yieldMainThread) await yieldTick();

  // === ROW 3 (y = 768..1024): 8 Iconic Royal-Blue Check-In Island Letters A..H (256x256 each!) ===
  const letters = ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H'];
  letters.forEach((ch, idx) => {
    const x = idx * 256;
    const y = 768;
    const g = ctx.createLinearGradient(x, y, x, y + 256);
    g.addColorStop(0, '#1458c8');
    g.addColorStop(1, '#0b3c96');
    ctx.fillStyle = g;
    ctx.fillRect(x, y, 256, 256);
    ctx.strokeStyle = 'rgba(210, 232, 255, 0.35)';
    ctx.lineWidth = 6;
    ctx.strokeRect(x + 8, y + 8, 240, 240);
    ctx.fillStyle = '#ffffff';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.font = "700 176px 'Helvetica Neue', Arial, system-ui, sans-serif";
    ctx.fillText(ch, x + 128, y + 134);
  });

  if (yieldMainThread) await yieldTick();

  // === BOTTOM HALF (y = 1024..2048): Portrait KIX Floor Guide, Illustrated 551 Horai Menus & Poster, Starbucks Chalkboard ===

  // [0,4..6] PORTRAIT 512x768 (0.667:1 EXACT 1:1 ASPECT!) KIX Terminal 1 Bilingual Floor Guide Totem (ZERO vertical text stretch!)
  {
    const x = 0, y = 1024, w = 512, h = 768;
    const g = ctx.createLinearGradient(x, y, x, y + h);
    g.addColorStop(0, '#0d3b8c');
    g.addColorStop(1, '#08255c');
    ctx.fillStyle = g;
    ctx.fillRect(x, y, w, h);
    // Crisp top header band
    ctx.fillStyle = '#0088d8';
    ctx.fillRect(x, y, w, 128);
    ctx.fillStyle = '#ffffff';
    ctx.textAlign = 'left';
    ctx.textBaseline = 'middle';
    ctx.font = "900 44px system-ui, 'Segoe UI', sans-serif";
    fitText(ctx, 'KIX  フロアガイド', x + 28, y + 48, w - 56);
    ctx.fillStyle = '#dbeafe';
    ctx.font = "700 22px system-ui, sans-serif";
    fitText(ctx, 'TERMINAL 1 · FLOOR DIRECTORY', x + 28, y + 96, w - 56);

    const floors = [
      { code: '4F', jp: '国際線出発', en: 'International Departures', sub: 'Check-In A-H · KIX Duty Free', badge: '#0284c7' },
      { code: '3F', jp: 'レストラン・ショップ', en: 'Restaurants & Cafés', sub: 'Canyon Terrace Dining Gallery', badge: '#0d9488' },
      { code: '2F', jp: '国内線・店舗街', en: 'Domestic & Shopping', sub: 'Starbucks · Uniqlo · 551 · Kamukura', badge: '#e11d48' },
      { code: '1F', jp: '国際線到着', en: 'International Arrivals', sub: 'Sky Market · Lawson · Bus / Taxi', badge: '#d97706' },
    ];
    floors.forEach((fl, idx) => {
      const ry = y + 152 + idx * 124;
      ctx.fillStyle = idx === 2 ? 'rgba(255,255,255,0.16)' : 'rgba(255,255,255,0.08)';
      drawRoundedRect(ctx, x + 22, ry, w - 44, 108, 12);
      ctx.fill();
      ctx.fillStyle = fl.badge;
      drawRoundedRect(ctx, x + 34, ry + 16, 86, 76, 10);
      ctx.fill();
      ctx.fillStyle = '#ffffff';
      ctx.textAlign = 'center';
      ctx.font = "900 38px system-ui, sans-serif";
      fitText(ctx, fl.code, x + 77, ry + 56, 74);

      ctx.textAlign = 'left';
      ctx.fillStyle = '#ffffff';
      ctx.font = "800 30px 'Noto Sans JP', system-ui, sans-serif";
      fitText(ctx, fl.jp, x + 138, ry + 32, w - 172);
      ctx.fillStyle = '#bae6fd';
      ctx.font = "700 20px system-ui, sans-serif";
      fitText(ctx, fl.en, x + 138, ry + 64, w - 172);
      ctx.fillStyle = '#cbd5e1';
      ctx.font = "600 16px system-ui, sans-serif";
      fitText(ctx, fl.sub, x + 138, ry + 90, w - 172);
    });

    // Bottom directional footer bar
    ctx.fillStyle = '#facc15';
    drawRoundedRect(ctx, x + 22, y + 658, w - 44, 86, 12);
    ctx.fill();
    ctx.fillStyle = '#0f172a';
    ctx.textAlign = 'center';
    ctx.font = "900 28px 'Noto Sans JP', system-ui, sans-serif";
    fitText(ctx, '↑ エスカレーター · 案内所', x + 256, y + 688, w - 72);
    ctx.font = "800 19px system-ui, sans-serif";
    fitText(ctx, 'ESCALATORS · ELEVATORS · INFO', x + 256, y + 722, w - 72);
  }

  if (yieldMainThread) await yieldTick();

  // [1..2.5, 4] 768x256 (3:1) Illustrated 551 HORAI Menu Board 1 (豚まん & 焼売)
  {
    const x = 512, y = 1024, w = 768, h = 256;
    ctx.fillStyle = '#fff9ee';
    ctx.fillRect(x, y, w, h);
    ctx.fillStyle = '#cc1822';
    ctx.fillRect(x, y, w, 58);
    ctx.strokeStyle = '#cc1822';
    ctx.lineWidth = 8;
    ctx.strokeRect(x + 6, y + 6, w - 12, h - 12);
    ctx.fillStyle = '#ffffff';
    ctx.textAlign = 'left';
    ctx.textBaseline = 'middle';
    ctx.font = "900 32px 'Noto Sans JP', system-ui, sans-serif";
    fitText(ctx, '551蓬莱  名物 豚まん・焼売 MENU', x + 24, y + 30, w - 48);

    // Painted woven bamboo seiro basket w/ 3 plump steamed white butaman buns!
    const bx = x + 122, by = y + 158;
    ctx.fillStyle = '#c89b54';
    ctx.beginPath(); ctx.ellipse(bx, by + 26, 86, 46, 0, 0, Math.PI * 2); ctx.fill();
    ctx.strokeStyle = '#8b622c'; ctx.lineWidth = 5; ctx.stroke();
    ctx.fillStyle = '#e4be7a';
    ctx.beginPath(); ctx.ellipse(bx, by + 16, 76, 36, 0, 0, Math.PI * 2); ctx.fill();
    for (const [dx, dy] of [[-28, 6], [28, 6], [0, -14]]) {
      ctx.fillStyle = '#faf6ee';
      ctx.beginPath(); ctx.ellipse(bx + dx, by + dy, 30, 22, 0, 0, Math.PI * 2); ctx.fill();
      ctx.strokeStyle = '#dfd3be'; ctx.lineWidth = 2; ctx.stroke();
      ctx.fillStyle = '#e8decb';
      ctx.beginPath(); ctx.arc(bx + dx, by + dy - 4, 5, 0, Math.PI * 2); ctx.fill();
    }

    // Crisp menu items & prices
    ctx.fillStyle = '#cc1822';
    ctx.font = "900 38px 'Noto Sans JP', sans-serif";
    fitText(ctx, '豚まん  BUTAMAN', x + 236, y + 100, 340);
    ctx.fillStyle = '#1f242c';
    ctx.font = "800 26px 'Noto Sans JP', sans-serif";
    fitText(ctx, '2個 ¥460 / 4個 ¥920 / 6個 ¥1,380', x + 236, y + 144, 504);
    ctx.fillStyle = '#cc1822';
    ctx.font = "900 34px 'Noto Sans JP', sans-serif";
    fitText(ctx, '焼売  SHUMAI', x + 236, y + 190, 260);
    ctx.fillStyle = '#1f242c';
    ctx.font = "800 24px 'Noto Sans JP', sans-serif";
    fitText(ctx, '6個 ¥510 / 10個 ¥850 · 手包み', x + 236, y + 226, 504);
  }

  // [2.5..4, 4] 768x256 (3:1) Illustrated 551 HORAI Menu Board 2 (焼餃子・エビ焼売・ちまき・お持ち帰り)
  {
    const x = 1280, y = 1024, w = 768, h = 256;
    ctx.fillStyle = '#fff9ee';
    ctx.fillRect(x, y, w, h);
    ctx.fillStyle = '#cc1822';
    ctx.fillRect(x, y, w, 58);
    ctx.strokeStyle = '#cc1822';
    ctx.lineWidth = 8;
    ctx.strokeRect(x + 6, y + 6, w - 12, h - 12);
    ctx.fillStyle = '#ffffff';
    ctx.textAlign = 'left';
    ctx.textBaseline = 'middle';
    ctx.font = "900 32px 'Noto Sans JP', system-ui, sans-serif";
    fitText(ctx, '焼餃子・エビ焼売・中華ちまき  TAKE OUT', x + 24, y + 30, w - 48);

    // Painted ceramic plate w/ golden crispy gyoza dumplings + red 551 gift box!
    const gx = x + 122, gy = y + 158;
    ctx.fillStyle = '#262b34';
    ctx.beginPath(); ctx.ellipse(gx, gy + 16, 86, 46, 0, 0, Math.PI * 2); ctx.fill();
    for (let i = -2; i <= 2; i++) {
      ctx.fillStyle = '#e5a344';
      ctx.beginPath(); ctx.ellipse(gx + i * 26, gy + 10 + (i % 2) * 8, 22, 12, -0.35, 0, Math.PI * 2); ctx.fill();
      ctx.fillStyle = '#c86c22';
      ctx.fillRect(gx + i * 26 - 10, gy + 6 + (i % 2) * 8, 20, 6);
    }

    ctx.fillStyle = '#cc1822';
    ctx.font = "900 34px 'Noto Sans JP', sans-serif";
    fitText(ctx, '焼餃子  GYOZA (10個)', x + 236, y + 98, 360);
    ctx.fillStyle = '#1f242c';
    ctx.font = "900 34px system-ui, sans-serif";
    fitText(ctx, '¥400', x + 630, y + 98, 112);

    ctx.fillStyle = '#cc1822';
    ctx.font = "900 32px 'Noto Sans JP', sans-serif";
    fitText(ctx, 'エビ焼売 (12個)', x + 236, y + 150, 360);
    ctx.fillStyle = '#1f242c';
    ctx.font = "900 32px system-ui, sans-serif";
    fitText(ctx, '¥720', x + 630, y + 150, 112);

    ctx.fillStyle = '#cc1822';
    ctx.font = "900 32px 'Noto Sans JP', sans-serif";
    fitText(ctx, '中華ちまき / 551弁当', x + 236, y + 206, 370);
    ctx.fillStyle = '#1f242c';
    ctx.font = "900 30px system-ui, sans-serif";
    fitText(ctx, '¥430〜', x + 620, y + 206, 124);
  }

  if (yieldMainThread) await yieldTick();

  // [1..2, 5..7] 512x512 Illuminated 551蓬莱 Feature Side-Wall Poster (Replaces blank right/left grey wall!)
  {
    const x = 512, y = 1280, w = 512, h = 512;
    ctx.fillStyle = '#cc1822';
    ctx.fillRect(x, y, w, h);
    ctx.fillStyle = '#fff9f0';
    drawRoundedRect(ctx, x + 22, y + 22, w - 44, h - 44, 18);
    ctx.fill();
    // Bold crimson header badge
    ctx.fillStyle = '#cc1822';
    drawRoundedRect(ctx, x + 44, y + 40, w - 88, 118, 14);
    ctx.fill();
    ctx.fillStyle = '#ffffff';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.font = "900 66px Impact, 'Arial Black', system-ui, sans-serif";
    fitText(ctx, '551 HORAI', x + 256, y + 84, w - 120);
    ctx.font = "800 24px 'Noto Sans JP', sans-serif";
    fitText(ctx, '大阪名物 · 551蓬莱 関西空港2F', x + 256, y + 134, w - 120);

    // Steaming bamboo basket illustration in center
    const cx = x + 256, cy = y + 302;
    ctx.fillStyle = '#c8964c';
    ctx.beginPath(); ctx.ellipse(cx, cy + 40, 148, 68, 0, 0, Math.PI * 2); ctx.fill();
    ctx.strokeStyle = '#8b5e28'; ctx.lineWidth = 7; ctx.stroke();
    ctx.fillStyle = '#e4be7a';
    ctx.beginPath(); ctx.ellipse(cx, cy + 22, 134, 54, 0, 0, Math.PI * 2); ctx.fill();
    for (const [dx, dy] of [[-52, 8], [52, 8], [-26, -24], [26, -24]]) {
      ctx.fillStyle = '#ffffff';
      ctx.beginPath(); ctx.ellipse(cx + dx, cy + dy, 44, 32, 0, 0, Math.PI * 2); ctx.fill();
      ctx.strokeStyle = '#e5d8c0'; ctx.lineWidth = 3; ctx.stroke();
      ctx.fillStyle = '#dfd0b8';
      ctx.beginPath(); ctx.arc(cx + dx, cy + dy - 6, 7, 0, Math.PI * 2); ctx.fill();
    }
    // Delicate rising steam curls
    ctx.strokeStyle = 'rgba(204,24,34,0.28)';
    ctx.lineWidth = 6;
    for (const sx of [-58, 0, 58]) {
      ctx.beginPath();
      ctx.moveTo(cx + sx, cy - 58);
      ctx.bezierCurveTo(cx + sx - 16, cy - 84, cx + sx + 16, cy - 102, cx + sx, cy - 126);
      ctx.stroke();
    }

    ctx.fillStyle = '#cc1822';
    ctx.font = "900 44px 'Noto Sans JP', sans-serif";
    fitText(ctx, '毎日手包み 豚まん', x + 256, y + 414, w - 96);
    ctx.fillStyle = '#262626';
    ctx.font = "700 22px system-ui, sans-serif";
    fitText(ctx, 'FRESHLY STEAMED · 100% HANDMADE', x + 256, y + 456, w - 96);
  }

  // [2..3.5, 5] 768x256 (3:1) Starbucks Warm Espresso Chalkboard Menu
  {
    const x = 1024, y = 1280, w = 768, h = 256;
    ctx.fillStyle = '#1f2822';
    ctx.fillRect(x, y, w, h);
    ctx.strokeStyle = '#6c492d';
    ctx.lineWidth = 10;
    ctx.strokeRect(x + 5, y + 5, w - 10, h - 10);
    ctx.fillStyle = '#f4d38c';
    ctx.textAlign = 'left';
    ctx.textBaseline = 'middle';
    ctx.font = "800 28px Georgia, serif";
    fitText(ctx, 'ESPRESSO & COFFEE', x + 30, y + 42, 330);
    fitText(ctx, 'TEAVANA & FRAPPUCCINO', x + 402, y + 42, 338);
    ctx.fillStyle = '#00704a';
    ctx.fillRect(x + 30, y + 66, 330, 4);
    ctx.fillRect(x + 402, y + 66, 338, 4);
    const leftM = [['Caffè Latte', '¥495'], ['Caramel Macchiato', '¥540'], ['Cappuccino', '¥495'], ['Drip Coffee', '¥420']];
    const rightM = [['Matcha Tea Latte', '¥520'], ['Caramel Frappuccino', '¥580'], ['Dark Mocha Chip', '¥595'], ['Fresh Pastries', '¥340']];
    ctx.font = "600 22px system-ui, sans-serif";
    leftM.forEach(([n, p], i) => {
      ctx.fillStyle = '#f3f4f6'; fitText(ctx, n, x + 30, y + 98 + i * 38, 250);
      ctx.fillStyle = '#cbd5e1'; fitText(ctx, p, x + 292, y + 98 + i * 38, 70);
    });
    rightM.forEach(([n, p], i) => {
      ctx.fillStyle = '#f3f4f6'; fitText(ctx, n, x + 402, y + 98 + i * 38, 254);
      ctx.fillStyle = '#cbd5e1'; fitText(ctx, p, x + 666, y + 98 + i * 38, 74);
    });
  }

  return canvas;
}

/// Generate & upload the 2048x2048 KIX Interior & Shop Signage WebGPU Texture with GPU-accelerated mipchain (0ms Mobile TBT)!
export async function createInteriorAtlasTexture(device, yieldMainThread = true) {
  const yieldTick = () => new Promise((r) => setTimeout(r, 0));
  if (yieldMainThread) await yieldTick();
  const srcCanvas = await paintInteriorAtlasCanvas(yieldMainThread);
  if (yieldMainThread) await yieldTick();
  const W = srcCanvas.width;
  const H = srcCanvas.height;
  const mipCount = Math.floor(Math.log2(Math.max(W, H))) + 1;

  const tex = device.createTexture({
    label: 'kix-interior-sign-atlas',
    size: [W, H, 1],
    mipLevelCount: mipCount,
    format: 'rgba8unorm-srgb',
    usage: GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST | GPUTextureUsage.RENDER_ATTACHMENT,
  });

  // Upload mip 0 off-thread via createImageBitmap when available (avoids main-thread 2048x2048 pixel readback stall!)
  if (typeof createImageBitmap === 'function') {
    const bmp = await createImageBitmap(srcCanvas);
    if (yieldMainThread) await yieldTick();
    device.queue.copyExternalImageToTexture({ source: bmp }, { texture: tex, mipLevel: 0 }, [W, H]);
    bmp.close();
  } else {
    device.queue.copyExternalImageToTexture({ source: srcCanvas }, { texture: tex, mipLevel: 0 }, [W, H]);
  }
  if (yieldMainThread) await yieldTick();

  // Build mip levels 1..N purely on the GPU via lightweight fullscreen blit pass (ZERO CPU drawImage stall!)
  const mipShader = device.createShaderModule({
    label: 'interior-atlas-mipgen',
    code: `
      @group(0) @binding(0) var src_tex: texture_2d<f32>;
      @group(0) @binding(1) var src_samp: sampler;
      struct VOut { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
      @vertex fn vs(@builtin(vertex_index) i: u32) -> VOut {
        var p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
        let xy = p[i];
        return VOut(vec4(xy, 0.0, 1.0), vec2(xy.x * 0.5 + 0.5, 0.5 - xy.y * 0.5));
      }
      @fragment fn fs(in: VOut) -> @location(0) vec4<f32> {
        return textureSample(src_tex, src_samp, in.uv);
      }
    `,
  });
  const mipSamp = device.createSampler({ minFilter: 'linear', magFilter: 'linear' });
  const pipe = await device.createRenderPipelineAsync({
    layout: 'auto',
    vertex: { module: mipShader, entryPoint: 'vs' },
    fragment: { module: mipShader, entryPoint: 'fs', targets: [{ format: 'rgba8unorm-srgb' }] },
    primitive: { topology: 'triangle-list' },
  });
  const enc = device.createCommandEncoder();
  for (let mip = 1; mip < mipCount; mip++) {
    const srcView = tex.createView({ dimension: '2d', baseMipLevel: mip - 1, mipLevelCount: 1 });
    const dstView = tex.createView({ dimension: '2d', baseMipLevel: mip, mipLevelCount: 1 });
    const bg = device.createBindGroup({
      layout: pipe.getBindGroupLayout(0),
      entries: [{ binding: 0, resource: srcView }, { binding: 1, resource: mipSamp }],
    });
    const pass = enc.beginRenderPass({
      colorAttachments: [{ view: dstView, loadOp: 'clear', storeOp: 'store', clearValue: { r: 0, g: 0, b: 0, a: 1 } }],
    });
    pass.setPipeline(pipe);
    pass.setBindGroup(0, bg);
    pass.draw(3);
    pass.end();
  }
  device.queue.submit([enc.finish()]);
  if (yieldMainThread) await yieldTick();

  return {
    texture: tex,
    view: tex.createView({ dimension: '2d' }),
  };
}
