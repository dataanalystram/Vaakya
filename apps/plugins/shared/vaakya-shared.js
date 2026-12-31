/*
 * Vaakya editor plugins: shared helpers (SRT parser, server URL, colour, JSON fallback).
 *
 * Written in ES3-compatible JavaScript on purpose: the same text runs in
 *   - After Effects ExtendScript (ES3; no String.trim, no Array.map, JSON not guaranteed),
 *   - Premiere Pro UXP (modern JS; loaded with require()),
 *   - Node.js (unit tests: node --test apps/plugins/shared/test).
 * Copies live in premiere/lib/ and inside aftereffects/Vaakya Captions.jsx; a unit test fails
 * if any copy drifts from this file. Edit here, then run apps/plugins/scripts/sync-shared.sh.
 */
var VaakyaShared = (function () {
  function trim(s) {
    return String(s).replace(/^[\s\uFEFF\u00A0]+|[\s\uFEFF\u00A0]+$/g, '');
  }

  /** "01:02:03,456" or "01:02:03.456" (hours may have 1+ digits, millis 1-3 digits) -> seconds, or null. */
  function parseTimestamp(s) {
    var m = /^(\d+):([0-5]?\d):([0-5]?\d)(?:[,.](\d{1,3}))?$/.exec(trim(s));
    if (!m) return null;
    var ms = m[4] ? parseInt((m[4] + '00').substring(0, 3), 10) : 0;
    return ((parseInt(m[1], 10) * 3600 + parseInt(m[2], 10) * 60 + parseInt(m[3], 10)) * 1000 + ms) / 1000;
  }

  /** Seconds -> "HH:MM:SS,mmm". */
  function formatTimestamp(t) {
    var ms = Math.round(Math.max(0, t) * 1000);
    function pad(n, w) {
      var s = String(n);
      while (s.length < w) s = '0' + s;
      return s;
    }
    return pad(Math.floor(ms / 3600000), 2) + ':' + pad(Math.floor(ms / 60000) % 60, 2) + ':' + pad(Math.floor(ms / 1000) % 60, 2) + ',' + pad(ms % 1000, 3);
  }

  /**
   * Parse SRT text into cues [{index, start, end, text}] (seconds; text lines joined by "\n").
   * Tolerates a BOM, CRLF/CR line endings, a missing index line, '.' millis, and cue settings after
   * the end time. Blocks without a valid timing line, or with end <= start, are skipped.
   */
  function parseSrt(text) {
    var lines = String(text || '').replace(/^\uFEFF/, '').replace(/\r\n?/g, '\n').split('\n');
    var cues = [];
    var i = 0;
    var arrow = /^\s*(\S+)\s+-->\s+(\S+)/;
    while (i < lines.length) {
      while (i < lines.length && trim(lines[i]) === '') i++;
      if (i >= lines.length) break;
      var idx = null;
      if (!arrow.test(lines[i]) && /^\d+$/.test(trim(lines[i])) && i + 1 < lines.length && arrow.test(lines[i + 1])) {
        idx = parseInt(trim(lines[i]), 10);
        i++;
      }
      var m = arrow.exec(lines[i]);
      if (!m) {
        while (i < lines.length && trim(lines[i]) !== '') i++;
        continue;
      }
      var start = parseTimestamp(m[1]);
      var end = parseTimestamp(m[2]);
      i++;
      var body = [];
      while (i < lines.length && trim(lines[i]) !== '') {
        body.push(lines[i].replace(/\s+$/, ''));
        i++;
      }
      if (start === null || end === null || !(end > start)) continue;
      cues.push({ index: idx === null ? cues.length + 1 : idx, start: start, end: end, text: body.join('\n') });
    }
    return cues;
  }

  /** "#RRGGBB" / "RRGGBB" / "#RGB" -> [r, g, b] in 0..1 (After Effects colour), or null. */
  function hexToRgb(hex) {
    var h = trim(hex).replace(/^#/, '');
    if (/^[0-9a-fA-F]{3}$/.test(h)) h = h.charAt(0) + h.charAt(0) + h.charAt(1) + h.charAt(1) + h.charAt(2) + h.charAt(2);
    if (!/^[0-9a-fA-F]{6}$/.test(h)) return null;
    return [parseInt(h.substring(0, 2), 16) / 255, parseInt(h.substring(2, 4), 16) / 255, parseInt(h.substring(4, 6), 16) / 255];
  }

  /**
   * "vaakya.app", "https://vaakya.app/", "https://vaakya.app/api" -> "https://vaakya.app/api".
   * Plain http is only accepted for localhost/127.0.0.1 (self-host dev); returns null otherwise.
   */
  function apiRoot(server) {
    var s = trim(server || '').replace(/\/+$/, '');
    if (s === '') return null;
    if (/^[a-z][a-z0-9+.-]*:\/\//i.test(s) && !/^https?:\/\//i.test(s)) return null;
    if (!/^https?:\/\//i.test(s)) s = 'https://' + s;
    var m = /^(https?):\/\/([^\/?#]+)(\/[^?#]*)?$/i.exec(s);
    if (!m) return null;
    var host = m[2].toLowerCase();
    if (m[1].toLowerCase() === 'http' && !/^(localhost|127\.0\.0\.1)(:\d+)?$/.test(host)) return null;
    var path = (m[3] || '').replace(/\/+$/, '');
    if (!/\/api$/.test(path)) path = path + '/api';
    return m[1].toLowerCase() + '://' + host + path;
  }

  /** Vaakya personal API key shape (Settings > API keys): vk_<12 hex>_<20-64 url-safe chars>. */
  function keyLooksValid(key) {
    return /^vk_[a-f0-9]{12}_[A-Za-z0-9_-]{20,64}$/.test(trim(key || ''));
  }

  /** Body for POST /api/engine/projects/:id/export-captions. */
  function exportBody(format, script) {
    var f = String(format || 'srt').toLowerCase();
    var s = String(script || 'native').toLowerCase();
    if (f !== 'srt' && f !== 'vtt' && f !== 'txt' && f !== 'json' && f !== 'ass') f = 'srt';
    if (s !== 'roman') s = 'native';
    return { format: f, script: s };
  }

  /** File-name-safe version of a project title. */
  function safeName(title) {
    var s = trim(title || '').replace(/[\\\/:*?"<>|\x00-\x1F]+/g, '-').replace(/\s+/g, ' ');
    return s === '' ? 'captions' : s.substring(0, 80);
  }

  /** Error text from an API error body ({error}, {errors:[{message}]}, {message}) or a fallback. */
  function errorText(status, body) {
    var o = null;
    try {
      o = typeof body === 'string' ? parseJson(body) : body;
    } catch (e) {
      o = null;
    }
    var msg = '';
    if (o && typeof o === 'object') {
      if (typeof o.error === 'string') msg = o.error;
      else if (o.errors && o.errors.length && o.errors[0] && typeof o.errors[0].message === 'string') msg = o.errors[0].message;
      else if (typeof o.message === 'string') msg = o.message;
    }
    if (msg === '') {
      if (status === 401) msg = 'The API key was refused. Create a new one in Vaakya > Settings > API keys.';
      else if (status === 403) msg = 'This key is not allowed to do that.';
      else msg = 'Vaakya answered HTTP ' + status + '.';
    }
    return msg;
  }

  /**
   * Strict JSON parser for hosts without a global JSON (older ExtendScript). Uses the native
   * JSON.parse when present. Never evals.
   */
  function parseJson(text) {
    if (typeof JSON !== 'undefined' && JSON && typeof JSON.parse === 'function') return JSON.parse(text);
    return parseJsonStrict(text);
  }

  function parseJsonStrict(text) {
    var s = String(text);
    var i = 0;
    function fail() {
      throw new Error('Invalid JSON at ' + i);
    }
    function ws() {
      while (i < s.length && ' \t\n\r'.indexOf(s.charAt(i)) >= 0) i++;
    }
    function str() {
      var out = '';
      i++;
      while (i < s.length) {
        var c = s.charAt(i++);
        if (c === '"') return out;
        if (c === '\\') {
          var e = s.charAt(i++);
          if (e === 'u') {
            var hx = s.substring(i, i + 4);
            if (!/^[0-9a-fA-F]{4}$/.test(hx)) fail();
            out += String.fromCharCode(parseInt(hx, 16));
            i += 4;
          } else if (e === 'n') out += '\n';
          else if (e === 't') out += '\t';
          else if (e === 'r') out += '\r';
          else if (e === 'b') out += '\b';
          else if (e === 'f') out += '\f';
          else if (e === '"' || e === '\\' || e === '/') out += e;
          else fail();
        } else out += c;
      }
      fail();
    }
    function val() {
      ws();
      var c = s.charAt(i);
      if (c === '{') {
        var o = {};
        i++;
        ws();
        if (s.charAt(i) === '}') {
          i++;
          return o;
        }
        for (;;) {
          ws();
          if (s.charAt(i) !== '"') fail();
          var k = str();
          ws();
          if (s.charAt(i++) !== ':') fail();
          o[k] = val();
          ws();
          var d = s.charAt(i++);
          if (d === '}') return o;
          if (d !== ',') fail();
        }
      }
      if (c === '[') {
        var a = [];
        i++;
        ws();
        if (s.charAt(i) === ']') {
          i++;
          return a;
        }
        for (;;) {
          a.push(val());
          ws();
          var d2 = s.charAt(i++);
          if (d2 === ']') return a;
          if (d2 !== ',') fail();
        }
      }
      if (c === '"') return str();
      if (s.substring(i, i + 4) === 'true') {
        i += 4;
        return true;
      }
      if (s.substring(i, i + 5) === 'false') {
        i += 5;
        return false;
      }
      if (s.substring(i, i + 4) === 'null') {
        i += 4;
        return null;
      }
      var m = /^-?(0|[1-9]\d*)(\.\d+)?([eE][+-]?\d+)?/.exec(s.substring(i));
      if (!m) fail();
      i += m[0].length;
      return parseFloat(m[0]);
    }
    var v = val();
    ws();
    if (i !== s.length) fail();
    return v;
  }

  return {
    trim: trim,
    parseTimestamp: parseTimestamp,
    formatTimestamp: formatTimestamp,
    parseSrt: parseSrt,
    hexToRgb: hexToRgb,
    apiRoot: apiRoot,
    keyLooksValid: keyLooksValid,
    exportBody: exportBody,
    safeName: safeName,
    errorText: errorText,
    parseJson: parseJson,
    parseJsonStrict: parseJsonStrict
  };
})();
if (typeof module !== 'undefined' && module.exports) module.exports = VaakyaShared;
