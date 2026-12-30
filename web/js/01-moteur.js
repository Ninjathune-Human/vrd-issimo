"use strict";
// Moteur Rust (WebAssembly) : JSON en entrée, JSON en sortie.
const $ = (s) => document.querySelector(s);
const Moteur = {
  ex: null,
  async charger() {
    const b = Uint8Array.from(atob($("#moteur").textContent.trim()), (c) => c.charCodeAt(0));
    this.ex = (await WebAssembly.instantiate(b, {})).instance.exports;
  },
  passer(octets, f) {
    const ex = this.ex, p = ex.alloc(octets.length);
    new Uint8Array(ex.memory.buffer, p, octets.length).set(octets);
    const o = f(p, octets.length), r = JSON.parse(new TextDecoder().decode(new Uint8Array(ex.memory.buffer, o, ex.out_len())));
    ex.dealloc(p, octets.length);
    if (r && r.error) throw new Error(r.error);
    return r;
  },
  appeler(nom, objet) { return this.passer(new TextEncoder().encode(JSON.stringify(objet)), (p, n) => this.ex[nom](p, n)); },
  relief(r) { return this.passer(new Uint8Array(r.z.buffer), (p, n) => this.ex.charger_relief(p, n, r.nx, r.o[0], r.o[1], r.pas[0], r.pas[1])); },
};
