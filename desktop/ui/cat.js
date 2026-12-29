/* DeskPH - gatito animado de donación.
   SVG y claves de animación tomados de Crimson.Hov 0.99.2 (Hovilden).
   Se muestra en la esquina del modal cuando está abierta la pestaña
   "Sobre DeskPH": saluda, invita a donar y la cajita abre los enlaces. */
(() => {
  "use strict";
  const CAT_SVG = "<svg id=\"scene\" viewBox=\"0 0 520 320\" xmlns=\"http://www.w3.org/2000/svg\" preserveAspectRatio=\"xMaxYMax meet\"><clipPath id=\"sceneclip\"><rect width=\"520\" height=\"320\"/></clipPath><g id=\"clipg\" clip-path=\"url(#sceneclip)\"><defs><radialGradient id=\"blush\" cx=\"50%\" cy=\"50%\" r=\"50%\"><stop offset=\"0\" stop-color=\"#d0707f\" stop-opacity=\"0.75\"/><stop offset=\"0.55\" stop-color=\"#c0687a\" stop-opacity=\"0.55\"/><stop offset=\"1\" stop-color=\"#c0687a\" stop-opacity=\"0\"/></radialGradient><radialGradient id=\"fur\" cx=\"50%\" cy=\"32%\" r=\"70%\"><stop offset=\"0\" stop-color=\"#453e55\"/><stop offset=\"1\" stop-color=\"#302b3c\"/></radialGradient><radialGradient id=\"belly\" cx=\"50%\" cy=\"40%\" r=\"60%\"><stop offset=\"0\" stop-color=\"#746781\"/><stop offset=\"1\" stop-color=\"#5b5069\"/></radialGradient><clipPath id=\"mouth-clip\"><path id=\"jaw-clip\" d=\"\"/></clipPath></defs><g id=\"cat-root\" transform=\"translate(240 35)\"><g class=\"cat-motion\" transform=\"translate(278 534) rotate(4) scale(0.94 1.06) translate(-214 -330)\" opacity=\"1\"><g id=\"tail\" fill=\"none\" stroke-linecap=\"round\" transform=\"translate(270 298.8101586733802) rotate(8.84162869206783) scale(1 1) translate(-270 -300)\" opacity=\"1\"><path d=\"M270 300 C304 312 322 292 314 272 C308 257 312 246 320 240\" stroke=\"#554d68\" stroke-width=\"19\"/><path d=\"M270 300 C304 312 322 292 314 272 C308 257 312 246 320 240\" stroke=\"#373145\" stroke-width=\"16.5\"/><path d=\"M312.5 250 C314 246 317 243 320 240\" stroke=\"#cbbfd3\" stroke-width=\"16.5\"/></g><g id=\"ears\" transform=\"translate(214 320) rotate(0) scale(1 1) translate(-214 -320)\" opacity=\"1\"><g class=\"ears-inner\"><g class=\"ear ear-left\" transform=\"translate(174 180) rotate(0) scale(1 1) translate(-174 -180)\" opacity=\"1\"><path d=\"M150 186 C144 164 149 142 161 128 C173 142 186 156 198 170 L192 205 L156 212 L150 186 Z\" fill=\"#373145\" stroke=\"#554d68\" stroke-width=\"1\" stroke-linejoin=\"round\"/><path d=\"M158 181 C157 161 159 145 164 134 C172 146 181 156 189 166 L184 196 L162 201 L158 181 Z\" fill=\"#b97284\" stroke=\"#dc98a8\" stroke-width=\"0.8\" stroke-opacity=\"0.55\" stroke-linejoin=\"round\"/></g><g class=\"ear ear-right\" transform=\"translate(254 180) rotate(0) scale(1 1) translate(-254 -180)\" opacity=\"1\"><path d=\"M278 186 C284 164 279 142 267 128 C255 142 242 156 230 170 L236 205 L272 212 L278 186 Z\" fill=\"#373145\" stroke=\"#554d68\" stroke-width=\"1\" stroke-linejoin=\"round\"/><path d=\"M270 181 C271 161 269 145 264 134 C256 146 247 156 239 166 L244 196 L266 201 L270 181 Z\" fill=\"#b97284\" stroke=\"#dc98a8\" stroke-width=\"0.8\" stroke-opacity=\"0.55\" stroke-linejoin=\"round\"/></g></g></g><g id=\"torso\" transform=\"translate(214 320) rotate(0) scale(1 1) translate(-214 -320)\" opacity=\"1\"><path d=\"M204 156 C204 145 208 139 213 136 C213 142 215 145 218 146 C220 141 224 139 229 139 C226 144 225 150 226 156 Z\" fill=\"#3f394e\" stroke=\"#554d68\" stroke-width=\"1\" stroke-linejoin=\"round\"/><circle cx=\"214\" cy=\"236\" r=\"84\" fill=\"url(#fur)\" stroke=\"#554d68\" stroke-width=\"1\"/><ellipse cx=\"214\" cy=\"281\" rx=\"47\" ry=\"35\" fill=\"url(#belly)\"/></g><g id=\"legs\" transform=\"translate(214 312) rotate(0) scale(1 1) translate(-214 -312)\" opacity=\"1\"><g transform=\"rotate(14 170 312)\"><ellipse cx=\"170\" cy=\"312\" rx=\"25\" ry=\"22\" fill=\"#373145\" stroke=\"#5d5471\" stroke-width=\"1.2\"/><g fill=\"#e39aa8\"><ellipse cx=\"170\" cy=\"319\" rx=\"10\" ry=\"8\"/><circle cx=\"158\" cy=\"307\" r=\"3.8\"/><circle cx=\"166\" cy=\"300.5\" r=\"3.8\"/><circle cx=\"175\" cy=\"300.5\" r=\"3.8\"/><circle cx=\"183\" cy=\"307\" r=\"3.8\"/></g></g><g transform=\"rotate(-14 258 312)\"><ellipse cx=\"258\" cy=\"312\" rx=\"25\" ry=\"22\" fill=\"#373145\" stroke=\"#5d5471\" stroke-width=\"1.2\"/><g fill=\"#e39aa8\"><ellipse cx=\"258\" cy=\"319\" rx=\"10\" ry=\"8\"/><circle cx=\"246\" cy=\"307\" r=\"3.8\"/><circle cx=\"254\" cy=\"300.5\" r=\"3.8\"/><circle cx=\"263\" cy=\"300.5\" r=\"3.8\"/><circle cx=\"271\" cy=\"307\" r=\"3.8\"/></g></g></g><g id=\"upper\" transform=\"translate(214 320) rotate(0) scale(1 1) translate(-214 -320)\" opacity=\"1\"><ellipse cx=\"162\" cy=\"230\" rx=\"29\" ry=\"29\" fill=\"url(#blush)\"/><ellipse cx=\"267\" cy=\"230\" rx=\"29\" ry=\"29\" fill=\"url(#blush)\"/><g id=\"eyes\" transform=\"translate(214 206) rotate(0) scale(1 1) translate(-214 -206)\" opacity=\"1\"><g id=\"eye-l\" transform=\"translate(173 206) rotate(0) scale(1 1) translate(-173 -206)\" opacity=\"1\"><g class=\"eye-open\" transform=\"translate(214 206) rotate(0) scale(1 1) translate(-214 -206)\" opacity=\"1\"><rect x=\"161\" y=\"201\" width=\"24\" height=\"10\" rx=\"5\" fill=\"#c23c42\"/><circle cx=\"167\" cy=\"204\" r=\"1.9\" fill=\"#fff\" opacity=\"0.85\"/></g><path class=\"eye-happy\" d=\"M163 210 Q173 197 183 210\" fill=\"none\" stroke=\"#c23c42\" stroke-width=\"6\" stroke-linecap=\"round\" opacity=\"0\" transform=\"translate(214 206) rotate(0) scale(1 1) translate(-214 -206)\"/></g><g id=\"eye-r\" transform=\"translate(255 206) rotate(0) scale(1 1) translate(-255 -206)\" opacity=\"1\"><g class=\"eye-open\" transform=\"translate(214 206) rotate(0) scale(1 1) translate(-214 -206)\" opacity=\"1\"><rect x=\"243\" y=\"201\" width=\"24\" height=\"10\" rx=\"5\" fill=\"#c23c42\"/><circle cx=\"249\" cy=\"204\" r=\"1.9\" fill=\"#fff\" opacity=\"0.85\"/></g><path class=\"eye-happy\" d=\"M245 210 Q255 197 265 210\" fill=\"none\" stroke=\"#c23c42\" stroke-width=\"6\" stroke-linecap=\"round\" opacity=\"0\" transform=\"translate(214 206) rotate(0) scale(1 1) translate(-214 -206)\"/></g></g><g id=\"mouth\" transform=\"translate(214 204) rotate(0) scale(1 1) translate(-214 -204)\" opacity=\"1\"><path d=\"M210 188.5 Q214 186.5 218 188.5 Q217 193 214 194 Q211 193 210 188.5 Z\" fill=\"#e39aa8\"/><path id=\"jaw\" d=\"\" fill=\"#241f2e\" stroke=\"#f2f2f5\" stroke-width=\"3.8\" stroke-linejoin=\"round\" opacity=\"0\"/><g clip-path=\"url(#mouth-clip)\"><ellipse id=\"tongue\" cx=\"214\" cy=\"216\" rx=\"6.5\" ry=\"4\" fill=\"#e39aa8\" opacity=\"0\"/></g><path d=\"M193 200 C197 206 203 207 207 202 C211 197 217 197 221 202 C225 207 231 206 235 200\" fill=\"none\" stroke=\"#f2f2f5\" stroke-width=\"4.4\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/></g><g class=\"whiskers whiskers-left\" fill=\"none\" stroke=\"#e8e8ed\" stroke-width=\"1.8\" stroke-linecap=\"round\" opacity=\"1\" transform=\"translate(152 226) rotate(0) scale(1 1) translate(-152 -226)\"><path d=\"M152 215 C137 210 120 205 105 200\"/><path d=\"M149 226 C134 226 115 225 101 223\"/><path d=\"M152 237 C138 241 121 245 108 250\"/></g><g class=\"whiskers whiskers-right\" fill=\"none\" stroke=\"#e8e8ed\" stroke-width=\"1.8\" stroke-linecap=\"round\" opacity=\"1\" transform=\"translate(276 226) rotate(0) scale(1 1) translate(-276 -226)\"><path d=\"M276 215 C291 210 308 205 323 200\"/><path d=\"M279 226 C294 226 313 225 327 223\"/><path d=\"M276 237 C290 241 307 245 320 250\"/></g><g class=\"paw paw-left\" transform=\"translate(174 276) rotate(0) scale(1 1) translate(-174 -276)\" opacity=\"1\"><g transform=\"rotate(-24 174 265)\"><ellipse cx=\"174\" cy=\"265\" rx=\"16\" ry=\"20\" fill=\"#423b51\" stroke=\"#665c7b\" stroke-width=\"1.2\"/><path d=\"M168 278 v5 M179 278 v5\" stroke=\"#8d81a0\" stroke-width=\"1.6\" stroke-linecap=\"round\"/></g></g><g class=\"paw paw-right\" transform=\"translate(254 276) rotate(0) scale(1 1) translate(-254 -276)\" opacity=\"1\"><g transform=\"rotate(24 254 265)\"><ellipse cx=\"254\" cy=\"265\" rx=\"16\" ry=\"20\" fill=\"#423b51\" stroke=\"#665c7b\" stroke-width=\"1.2\"/><path d=\"M248 278 v5 M259 278 v5\" stroke=\"#8d81a0\" stroke-width=\"1.6\" stroke-linecap=\"round\"/></g></g></g></g></g><g id=\"bubble\" transform=\"translate(339 240) rotate(0) scale(0.25 0.25) translate(-339 -240)\" opacity=\"0\"><rect id=\"brect\" x=\"93.186279296875\" y=\"218\" width=\"232.813720703125\" height=\"44\" rx=\"14\" fill=\"#fbf3f6\"/><path d=\"M325 231 L339 240 L325 249 Z\" fill=\"#fbf3f6\"/><text id=\"btext\" x=\"107.186279296875\" y=\"241\" fill=\"#2f2a3b\" font-family=\"ui-sans-serif,system-ui,Segoe UI,sans-serif\" font-weight=\"600\" font-size=\"15\" dominant-baseline=\"middle\">¡Hola! 💜</text></g></g></svg>";
  const CAT_LAYERS = [{"id": "body", "sel": ".cat-motion", "p": [214, 330]}, {"id": "tail", "sel": "#tail", "p": [272, 300]}, {"id": "ears", "sel": "#ears", "p": [214, 320]}, {"id": "earL", "sel": ".ear-left", "p": [174, 180]}, {"id": "earR", "sel": ".ear-right", "p": [254, 180]}, {"id": "torso", "sel": "#torso", "p": [214, 320]}, {"id": "legs", "sel": "#legs", "p": [214, 312]}, {"id": "upper", "sel": "#upper", "p": [214, 320]}, {"id": "pawL", "sel": ".paw-left", "p": [174, 262]}, {"id": "pawR", "sel": ".paw-right", "p": [254, 262]}, {"id": "eyes", "sel": "#eyes", "p": [214, 206]}, {"id": "eyeL", "sel": "#eye-l", "p": [173, 206]}, {"id": "eyeR", "sel": "#eye-r", "p": [255, 206]}, {"id": "open", "sel": ".eye-open", "p": [214, 206]}, {"id": "happy", "sel": ".eye-happy", "p": [214, 206], "def": {"o": 0}}, {"id": "mouth", "sel": "#mouth", "p": [214, 204]}, {"id": "whL", "sel": ".whiskers-left", "p": [152, 226]}, {"id": "whR", "sel": ".whiskers-right", "p": [276, 226]}, {"id": "bubble", "sel": "#bubble", "p": [339, 240]}];
  const CAT_PIVOTS = {"pawL": [174, 276], "pawR": [254, 276], "tail": [270, 300]};
  const CAT_KEYS = {"upper": [{"t": 1.55, "v": {"y": 0, "r": 0}, "e": "suave"}, {"t": 2.15, "v": {"y": -1.6, "r": -1.1}, "e": "suave"}, {"t": 2.9, "v": {"y": -1.1, "r": 0.8}, "e": "suave"}, {"t": 3.65, "v": {"y": -1.8, "r": -1}, "e": "suave"}, {"t": 4.45, "v": {"y": -0.8, "r": 0.7}, "e": "suave"}, {"t": 5.4, "v": {"y": 0, "r": 0}, "e": "suave"}], "body": [{"t": 0, "v": {"x": 64, "y": 204, "r": 4, "sx": 0.94, "sy": 1.06}, "e": "salida"}, {"t": 0.72, "v": {"x": -3, "y": -7, "r": -7, "sx": 1.04, "sy": 0.96}, "e": "rebote"}, {"t": 1.15, "v": {"x": 0, "y": 0, "r": -3, "sx": 1, "sy": 1}, "e": "suave"}, {"t": 2.1, "v": {"y": 2, "r": -2, "sx": 1.008, "sy": 0.992}, "e": "suave"}, {"t": 3.1, "v": {"y": -1, "r": -3, "sx": 0.995, "sy": 1.005}, "e": "suave"}, {"t": 4.2, "v": {"y": 2, "r": -2, "sx": 1.008, "sy": 0.992}, "e": "suave"}, {"t": 5.3, "v": {"y": -1, "r": -3, "sx": 0.995, "sy": 1.005}, "e": "suave"}, {"t": 6.5, "v": {"y": 1, "r": -2, "sx": 1.005, "sy": 0.995}, "e": "suave"}, {"t": 7.4, "v": {"y": 0, "r": -3, "sx": 1, "sy": 1}, "e": "suave"}, {"t": 8.35, "v": {"x": -3, "y": -6, "r": -6, "sx": 1.03, "sy": 0.97}, "e": "rebote"}, {"t": 9.2, "v": {"x": 64, "y": 204, "r": 4, "sx": 0.94, "sy": 1.06}, "e": "suave"}], "tail": [{"t": 0, "v": {"r": -7, "y": 0}, "e": "suave"}, {"t": 0.8, "v": {"r": 7, "y": -2}, "e": "suave"}, {"t": 1.6, "v": {"r": 13, "y": 0}, "e": "suave"}, {"t": 2.4, "v": {"r": 4, "y": 2}, "e": "suave"}, {"t": 3.2, "v": {"r": -11, "y": 1}, "e": "suave"}, {"t": 4, "v": {"r": -13, "y": -1}, "e": "suave"}, {"t": 4.8, "v": {"r": -3, "y": -2}, "e": "suave"}, {"t": 5.6, "v": {"r": 10, "y": 0}, "e": "suave"}, {"t": 6.4, "v": {"r": 13, "y": 2}, "e": "suave"}, {"t": 7.2, "v": {"r": 3, "y": 1}, "e": "suave"}, {"t": 8, "v": {"r": -9, "y": -1}, "e": "suave"}, {"t": 9.2, "v": {"r": -7, "y": 0}, "e": "suave"}], "pawL": [{"t": 0, "v": {"x": 0, "y": 0, "r": 0}, "e": "suave"}, {"t": 1.25, "v": {"x": 0, "y": 0, "r": 0}, "e": "suave"}, {"t": 1.75, "v": {"x": -29, "y": -56, "r": 145}, "e": "rebote"}, {"t": 2.15, "v": {"x": -30, "y": -61, "r": 170}, "e": "suave"}, {"t": 2.55, "v": {"x": -34, "y": -58, "r": 150}, "e": "suave"}, {"t": 2.95, "v": {"x": -30, "y": -61, "r": 170}, "e": "suave"}, {"t": 3.35, "v": {"x": -34, "y": -58, "r": 150}, "e": "suave"}, {"t": 3.75, "v": {"x": -30, "y": -61, "r": 170}, "e": "suave"}, {"t": 4.15, "v": {"x": -34, "y": -58, "r": 150}, "e": "suave"}, {"t": 4.55, "v": {"x": -30, "y": -61, "r": 170}, "e": "suave"}, {"t": 5.05, "v": {"x": -29, "y": -56, "r": 145}, "e": "suave"}, {"t": 5.65, "v": {"x": 0, "y": 0, "r": 0}, "e": "rebote"}, {"t": 9.2, "v": {"x": 0, "y": 0, "r": 0}, "e": "suave"}], "pawR": [{"t": 0, "v": {"x": 0, "y": 0, "r": 0}, "e": "suave"}, {"t": 1.2, "v": {"x": 1, "y": 1, "r": -2}, "e": "suave"}, {"t": 3.5, "v": {"x": 2, "y": 2, "r": 2}, "e": "suave"}, {"t": 6.2, "v": {"x": 0, "y": 1, "r": -2}, "e": "suave"}, {"t": 9.2, "v": {"x": 0, "y": 0, "r": 0}, "e": "suave"}], "open": [{"t": 0, "v": {"o": 1}, "e": "escalon"}, {"t": 1.05, "v": {"o": 0}, "e": "escalon"}, {"t": 1.22, "v": {"o": 1}, "e": "escalon"}, {"t": 3.25, "v": {"o": 0}, "e": "escalon"}, {"t": 3.43, "v": {"o": 1}, "e": "escalon"}, {"t": 5.65, "v": {"o": 0}, "e": "escalon"}, {"t": 5.83, "v": {"o": 1}, "e": "escalon"}, {"t": 7.7, "v": {"o": 0}, "e": "escalon"}, {"t": 7.9, "v": {"o": 1}, "e": "escalon"}], "happy": [{"t": 0, "v": {"o": 0}, "e": "escalon"}, {"t": 1.05, "v": {"o": 1}, "e": "escalon"}, {"t": 1.22, "v": {"o": 0}, "e": "escalon"}, {"t": 3.25, "v": {"o": 1}, "e": "escalon"}, {"t": 3.43, "v": {"o": 0}, "e": "escalon"}, {"t": 5.65, "v": {"o": 1}, "e": "escalon"}, {"t": 5.83, "v": {"o": 0}, "e": "escalon"}, {"t": 7.7, "v": {"o": 1}, "e": "escalon"}, {"t": 7.9, "v": {"o": 0}, "e": "escalon"}], "bubble": [{"t": 0, "v": {"sx": 0.2, "sy": 0.2, "o": 0}, "e": "suave"}, {"t": 1.35, "v": {"sx": 0.2, "sy": 0.2, "o": 0}, "e": "salida"}, {"t": 1.8, "v": {"sx": 1.05, "sy": 1.05, "o": 1}, "e": "rebote"}, {"t": 2.1, "v": {"sx": 1, "sy": 1, "o": 1}, "e": "suave"}, {"t": 6.8, "v": {"sx": 1, "sy": 1, "o": 1}, "e": "suave"}, {"t": 7.25, "v": {"sx": 0.2, "sy": 0.2, "o": 0}, "e": "entrada"}], "earL": [{"t": 0, "v": {"r": 0}, "e": "suave"}, {"t": 3.5, "v": {"r": -12}, "e": "rebote"}, {"t": 3.95, "v": {"r": 3}, "e": "suave"}, {"t": 4.35, "v": {"r": 0}, "e": "suave"}, {"t": 6.1, "v": {"r": -7}, "e": "suave"}, {"t": 6.5, "v": {"r": 0}, "e": "suave"}], "earR": [{"t": 0, "v": {"r": 0}, "e": "suave"}, {"t": 2.8, "v": {"r": 7}, "e": "suave"}, {"t": 3.2, "v": {"r": -3}, "e": "suave"}, {"t": 3.6, "v": {"r": 0}, "e": "suave"}, {"t": 6.1, "v": {"r": 5}, "e": "suave"}, {"t": 6.5, "v": {"r": 0}, "e": "suave"}], "mouth": [{"t": 0, "v": {"y": 0, "sy": 1}, "e": "suave"}, {"t": 1.8, "v": {"y": -1, "sy": 1.08}, "e": "suave"}, {"t": 2.4, "v": {"y": 0, "sy": 1}, "e": "suave"}, {"t": 5.7, "v": {"y": -1, "sy": 1.05}, "e": "suave"}, {"t": 6.3, "v": {"y": 0, "sy": 1}, "e": "suave"}], "whL": [{"t": 0, "v": {"r": 0}, "e": "suave"}, {"t": 2, "v": {"r": -4}, "e": "suave"}, {"t": 2.8, "v": {"r": 3}, "e": "suave"}, {"t": 3.6, "v": {"r": -3}, "e": "suave"}, {"t": 4.4, "v": {"r": 2}, "e": "suave"}, {"t": 5.2, "v": {"r": 0}, "e": "suave"}], "whR": [{"t": 0, "v": {"r": 0}, "e": "suave"}, {"t": 2, "v": {"r": 4}, "e": "suave"}, {"t": 2.8, "v": {"r": -3}, "e": "suave"}, {"t": 3.6, "v": {"r": 3}, "e": "suave"}, {"t": 4.4, "v": {"r": -2}, "e": "suave"}, {"t": 5.2, "v": {"r": 0}, "e": "suave"}]};
  const CAT_DURATION = 9.2;

  const GREETINGS = {
    es: ["¡Hola! ¿Un café? 💜", "Apoya a DeskPH 💜", "¿Me invitas un café?", "Ko-fi te espera 💜", "PayPal también 💜", "Donar ayuda mucho 💜", "Gracias por tu apoyo", "Tu donación motiva ✨", "¡Invítame un café! ☕"],
    en: ["Hi! Coffee? 💜", "Support DeskPH 💜", "Buy me a coffee?", "Ko-fi is waiting 💜", "PayPal works too 💜", "Donations help 💜", "Thanks for the help 💜", "You keep me going ✨", "Treat me to coffee ☕"],
  };

  const DONATION_LINKS = [
    { id: "kofi", label: "Ko-fi", url: "https://ko-fi.com/hovilden", titleEs: "Apoyar en Ko-fi", titleEn: "Support on Ko-fi", subEs: "Invítame un café", subEn: "Buy me a coffee" },
    { id: "paypal", label: "PayPal", url: "https://www.paypal.com/paypalme/hovilden", titleEs: "Donar con PayPal", titleEn: "Donate with PayPal", subEs: "Enviar una donación", subEn: "Send a donation" },
  ];

  const FIRST_MS = 500;
  const NEXT_MS = 1500;
  const NEXT_JITTER_MS = 900;
  const LEAVE_MS = 520;
  const MENU_LEAVE_MS = 170;

  const EASE = {
    suave: (u) => (u < 0.5 ? 4 * u * u * u : 1 - Math.pow(-2 * u + 2, 3) / 2),
    entrada: (u) => u * u * u,
    salida: (u) => 1 - Math.pow(1 - u, 3),
    rebote: (u) => 1 + 2.70158 * Math.pow(u - 1, 3) + 1.70158 * Math.pow(u - 1, 2),
    escalon: () => 0,
  };
  const PROPS = [["x", 0], ["y", 0], ["r", 0], ["sx", 1], ["sy", 1], ["o", 1]];
  const MIRROR_PAIR = { pawL: "pawR", pawR: "pawL", earL: "earR", earR: "earL", whL: "whR", whR: "whL" };

  function mirrorKeys() {
    const out = {};
    for (const [rawId, rawKeys] of Object.entries(CAT_KEYS)) {
      const source = CAT_KEYS[MIRROR_PAIR[rawId] || rawId] || rawKeys;
      out[rawId] = source.map((key) => {
        const v = Object.assign({}, key.v);
        if ("x" in v) v.x = -v.x;
        if ("r" in v) v.r = -v.r;
        return Object.assign({}, key, { v });
      });
    }
    return out;
  }
  const MIRRORED_KEYS = mirrorKeys();

  function valueAt(keys, prop, t, fallback) {
    let a = null;
    let b = null;
    for (const key of keys) {
      if (!(prop in key.v)) continue;
      if (key.t <= t) a = key;
      else { b = key; break; }
    }
    if (!a) return b ? (b.v[prop] != null ? b.v[prop] : fallback) : fallback;
    if (!b) return a.v[prop] != null ? a.v[prop] : fallback;
    const aa = a.v[prop] != null ? a.v[prop] : fallback;
    const bb = b.v[prop] != null ? b.v[prop] : fallback;
    const ease = EASE[a.e || "suave"] || EASE.suave;
    const span = b.t - a.t;
    const u = span > 0 ? (t - a.t) / span : 1;
    return aa + (bb - aa) * ease(Math.min(1, Math.max(0, u)));
  }

  function valuesOf(layer, keys, t) {
    const list = keys[layer.id] || [];
    const out = {};
    for (const [prop, def] of PROPS) {
      const fallback = layer.def && layer.def[prop] != null ? layer.def[prop] : def;
      out[prop] = valueAt(list, prop, t, fallback);
    }
    return out;
  }

  const BUBBLE_FONT = 15;
  const BUBBLE_MIN_FONT = 10.5;
  const BUBBLE_PAD_X = 13;
  const BUBBLE_MAX_W = 134;

  function createVisual(parent, side, greeting) {
    const host = document.createElement("div");
    host.className = "ad-cat-visual";
    host.setAttribute("aria-hidden", "true");
    host.innerHTML = CAT_SVG;
    const svg = host.querySelector("svg");
    if (!svg) return null;
    // Se inserta antes de medir el texto: getComputedTextLength devuelve 0
    // en un SVG que todavía no está en el documento.
    parent.insertBefore(host, parent.firstChild);
    svg.setAttribute("viewBox", side === "right" ? "185 140 335 180" : "0 140 335 180");
    svg.setAttribute("preserveAspectRatio", "xMidYMid meet");
    const catRoot = svg.querySelector("#cat-root");
    if (catRoot) catRoot.setAttribute("transform", side === "left" ? "translate(-150 35)" : "translate(240 35)");

    const bt = svg.querySelector("#btext");
    const br = svg.querySelector("#brect");
    const tip = svg.querySelector("#bubble > path");
    if (bt) bt.textContent = greeting;
    if (bt && br) {
      bt.setAttribute("font-size", String(BUBBLE_FONT));
      let textWidth = 0;
      try { textWidth = bt.getComputedTextLength(); } catch (e) { textWidth = 0; }
      if (!textWidth) textWidth = Math.max(0, greeting.length * 7.2);
      const available = BUBBLE_MAX_W - BUBBLE_PAD_X * 2;
      if (textWidth > available) {
        const fontSize = Math.max(BUBBLE_MIN_FONT, (BUBBLE_FONT * available) / textWidth);
        bt.setAttribute("font-size", fontSize.toFixed(2));
        try { textWidth = bt.getComputedTextLength(); } catch (e) { textWidth = (textWidth * fontSize) / BUBBLE_FONT; }
      }
      const w = Math.min(BUBBLE_MAX_W, Math.max(60, textWidth + BUBBLE_PAD_X * 2));
      if (side === "right") {
        br.setAttribute("x", String(326 - w));
        br.setAttribute("width", String(w));
        bt.setAttribute("x", String(326 - w + BUBBLE_PAD_X));
        if (tip) tip.setAttribute("d", "M325 231 L339 240 L325 249 Z");
      } else {
        br.setAttribute("x", "194");
        br.setAttribute("width", String(w));
        bt.setAttribute("x", String(194 + BUBBLE_PAD_X));
        if (tip) tip.setAttribute("d", "M195 231 L181 240 L195 249 Z");
      }
    }

    const keys = side === "left" ? MIRRORED_KEYS : CAT_KEYS;
    const bound = CAT_LAYERS.map((layer) => ({
      layer,
      nodes: Array.from(svg.querySelectorAll(layer.sel)),
      lastTransform: "",
      lastOpacity: -1,
    }));
    const apply = (t) => {
      for (const item of bound) {
        const { layer } = item;
        const v = valuesOf(layer, keys, t);
        const pivot = layer.id === "bubble" && side === "left" ? [181, 240] : (CAT_PIVOTS[layer.id] || layer.p);
        const transform = `translate(${pivot[0] + v.x} ${pivot[1] + v.y}) rotate(${v.r}) scale(${v.sx} ${v.sy}) translate(${-pivot[0]} ${-pivot[1]})`;
        const opacity = Math.min(1, Math.max(0, v.o));
        if (item.lastTransform !== transform) {
          for (const node of item.nodes) node.setAttribute("transform", transform);
          item.lastTransform = transform;
        }
        if (item.lastOpacity !== opacity) {
          for (const node of item.nodes) node.setAttribute("opacity", String(opacity));
          item.lastOpacity = opacity;
        }
      }
    };

    apply(0);
    let raf = 0;
    let last = 0;
    let t = 0;
    const tick = (now) => {
      if (!last) last = now;
      t += Math.min((now - last) / 1000, 0.1);
      last = now;
      if (t >= CAT_DURATION) { apply(CAT_DURATION); raf = 0; return; }
      apply(t);
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return {
      host,
      stop() { if (raf) cancelAnimationFrame(raf); raf = 0; },
    };
  }

  function icon(name) {
    return window.DeskPHIcons ? window.DeskPHIcons.svg(name) : "";
  }

  /**
   * Monta el gatito dentro de `root` (que debe ser un contenedor con
   * position: relative, normalmente el modal de Configuración).
   * options: { getLang, openUrl }.
   * Devuelve { setActive(bool) }.
   */
  function mount(root, options) {
    const opts = options || {};
    const getLang = opts.getLang || (() => "es");
    const openUrl = opts.openUrl || (() => {});
    const strings = () => {
      const en = getLang() === "en" || getLang() === "zh" || getLang() === "ja";
      return en ? {
        support: "Support DeskPH",
        intro: "If you like the app, you can support the project here:",
        close: "Close", gift: "Support DeskPH",
      } : {
        support: "Apoyar a DeskPH",
        intro: "Si te gusta la app, puedes apoyar el proyecto aquí:",
        close: "Cerrar", gift: "Apoyar a DeskPH",
      };
    };

    let active = false;
    let sequence = 0;
    let lastGreeting = -1;
    let lastSide = "left";
    let visit = null;
    let visual = null;
    let catFinished = false;
    let leaving = false;
    let menuOpen = false;
    let menuClosing = false;
    let hovered = false;
    let startTimer = 0;
    let endTimer = 0;
    let leaveTimer = 0;
    let menuLeaveTimer = 0;

    const layer = document.createElement("div");
    layer.className = "ad-cat-layer ad-cat-right";
    layer.hidden = true;
    const box = document.createElement("button");
    box.type = "button";
    box.className = "ad-cat-box";
    box.setAttribute("aria-haspopup", "dialog");
    box.setAttribute("aria-expanded", "false");
    box.innerHTML = icon("gift");
    layer.appendChild(box);

    const t = strings();
    box.setAttribute("aria-label", t.gift);

    const pop = document.createElement("div");
    pop.className = "ad-donate-popover ad-donate-right";
    pop.setAttribute("role", "dialog");
    pop.setAttribute("aria-label", t.support);
    pop.hidden = true;
    const linkHtml = DONATION_LINKS.map((link) => {
      const en = getLang() === "en" || getLang() === "zh" || getLang() === "ja";
      return `<a class="ad-donate-link" href="${link.url}" data-url="${link.url}" title="${en ? link.titleEn : link.titleEs}">
        <span class="ad-donate-link-label">${link.label}</span>
        <span class="ad-donate-link-sub">${en ? link.subEn : link.subEs}</span>
      </a>`;
    }).join("");
    pop.innerHTML = `<div class="ad-donate-head"><strong>${t.support}</strong>
        <button type="button" class="ad-donate-close" title="${t.close}" aria-label="${t.close}">${icon("x")}</button></div>
      <p class="ad-donate-intro">${t.intro}</p>
      <div class="ad-donate-links">${linkHtml}</div>`;

    root.appendChild(layer);
    root.appendChild(pop);

    function clearTimer(name) {
      if (name === "start" && startTimer) { clearTimeout(startTimer); startTimer = 0; }
      if (name === "end" && endTimer) { clearTimeout(endTimer); endTimer = 0; }
      if (name === "leave" && leaveTimer) { clearTimeout(leaveTimer); leaveTimer = 0; }
      if (name === "menu" && menuLeaveTimer) { clearTimeout(menuLeaveTimer); menuLeaveTimer = 0; }
    }
    function clearAllTimers() {
      clearTimer("start"); clearTimer("end"); clearTimer("leave"); clearTimer("menu");
    }

    function closeMenuNow() {
      clearTimer("menu");
      menuOpen = false;
      menuClosing = false;
      pop.hidden = true;
      pop.classList.remove("is-closing");
      box.setAttribute("aria-expanded", "false");
    }

    function requestCloseMenu() {
      if (!menuOpen || menuClosing) return;
      menuClosing = true;
      pop.classList.add("is-closing");
      menuLeaveTimer = setTimeout(() => {
        menuLeaveTimer = 0;
        closeMenuNow();
        if (active && visit && catFinished && !leaving) beginLeave();
      }, MENU_LEAVE_MS);
    }

    function toggleMenu() {
      if (!visit || leaving) return;
      if (menuOpen) { requestCloseMenu(); return; }
      clearTimer("menu");
      menuClosing = false;
      pop.classList.remove("is-closing");
      pop.hidden = false;
      menuOpen = true;
      box.setAttribute("aria-expanded", "true");
    }

    function beginLeave() {
      if (leaving || !visit) return;
      leaving = true;
      layer.classList.add("is-leaving");
      clearTimer("leave");
      leaveTimer = setTimeout(() => {
        leaveTimer = 0;
        if (visual) { visual.stop(); visual.host.remove(); visual = null; }
        layer.hidden = true;
        layer.classList.remove("is-leaving", "is-ghost");
        visit = null;
        leaving = false;
        catFinished = false;
        hovered = false;
        closeMenuNow();
        if (active) scheduleNext(NEXT_MS + Math.random() * NEXT_JITTER_MS);
      }, LEAVE_MS);
    }

    function startVisit() {
      if (!active) return;
      const langKey = (getLang() === "en" || getLang() === "zh" || getLang() === "ja") ? "en" : "es";
      const list = GREETINGS[langKey] || GREETINGS.es;
      let idx = Math.floor(Math.random() * list.length);
      if (list.length > 1 && idx === lastGreeting) idx = (idx + 1) % list.length;
      lastGreeting = idx;
      const side = lastSide === "left" ? "right" : "left";
      lastSide = side;
      const key = ++sequence;
      visit = { key, side, textIndex: idx };
      catFinished = false;
      leaving = false;
      hovered = false;
      layer.className = `ad-cat-layer ad-cat-${side}`;
      layer.setAttribute("data-side", side);
      pop.className = `ad-donate-popover ad-donate-${side}`;
      closeMenuNow();
      layer.hidden = false;
      box.setAttribute("aria-expanded", "false");
      if (visual) { visual.stop(); visual.host.remove(); visual = null; }
      visual = createVisual(layer, side, list[idx]);
      clearTimer("end");
      endTimer = setTimeout(() => {
        endTimer = 0;
        if (!active || !visit || visit.key !== key) return;
        catFinished = true;
        if (!menuOpen) beginLeave();
      }, Math.round(CAT_DURATION * 1000) + 150);
    }

    function scheduleNext(delay) {
      clearTimer("start");
      startTimer = setTimeout(() => {
        startTimer = 0;
        if (active && !visit) startVisit();
      }, delay);
    }

    // Hover por coordenadas: la capa no recibe clics (pointer-events: none),
    // así que se detecta con el puntero global y el gato se vuelve translúcido.
    function onPointerMove(event) {
      if (!visit || layer.hidden) { setHovered(false); return; }
      const rect = layer.getBoundingClientRect();
      const inside = event.clientX >= rect.left && event.clientX <= rect.right
        && event.clientY >= rect.top && event.clientY <= rect.bottom;
      setHovered(inside);
    }
    function setHovered(next) {
      if (next === hovered) return;
      hovered = next;
      layer.classList.toggle("is-ghost", next);
    }
    window.addEventListener("pointermove", onPointerMove, { passive: true });

    function onPointerDown(event) {
      if (!menuOpen || menuClosing) return;
      const target = event.target;
      if (pop.contains(target) || box.contains(target)) return;
      requestCloseMenu();
    }
    document.addEventListener("pointerdown", onPointerDown, true);

    function onKeyDown(event) {
      if (event.key === "Escape" && menuOpen) {
        event.stopPropagation();
        event.preventDefault();
        requestCloseMenu();
      }
    }
    window.addEventListener("keydown", onKeyDown, true);

    box.addEventListener("click", (event) => {
      event.stopPropagation();
      toggleMenu();
    });
    pop.querySelector(".ad-donate-close").addEventListener("click", (event) => {
      event.stopPropagation();
      requestCloseMenu();
    });
    pop.querySelectorAll(".ad-donate-link").forEach((link) => {
      link.addEventListener("click", (event) => {
        event.preventDefault();
        const url = link.getAttribute("data-url");
        requestCloseMenu();
        if (url) openUrl(url);
      });
    });

    function setActive(next) {
      next = !!next;
      if (next === active) return;
      active = next;
      if (!active) {
        clearAllTimers();
        closeMenuNow();
        if (visual) { visual.stop(); visual.host.remove(); visual = null; }
        layer.hidden = true;
        layer.classList.remove("is-leaving", "is-ghost");
        visit = null;
        catFinished = false;
        leaving = false;
        hovered = false;
      } else {
        scheduleNext(FIRST_MS);
      }
    }

    return { setActive };
  }

  window.DeskPHCat = { mount };
})();
