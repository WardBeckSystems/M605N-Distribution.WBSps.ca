/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The DISTRIBUTION bucket: ten M605N DAs, one bucket (the Tap's ids: DA, DA.2 … DA.10). Each DA has:
 *
 *   INPUT     The stream that it distributes, any width: a SAP (Session Announcement Protocol) or RAVENNA (RAVENNA audio-over-IP
 *             technology) stream on the network, or one of the
 *             transmitters of this TAP. Its screen is green while the stream is heard. A click lists the streams.
 *   OUTPUTS   Eight: the same stream announced again, each under its own SDP (Session Description Protocol) (its own name, its own session).
 *             Each output has a screen with its name (a click opens the keyboard to name it; ENTER with no text
 *             gives the default). While the output is announced, the lamp at its left is lit and the screen is
 *             green and bright; else the lamp is dark and the screen red and dim (some looks draw red and
 *             green in one colour). The key next to it switches that output on or off.
 *   ANNOUNCE  Where the outputs are announced: SAP, RAVENNA, NMOS (Networked Media Open Specifications).
 *
 * The TAP does the work (rust/ of this repository → /api/dist). No audio is copied: a receiver that takes an output takes
 * the multicast of the source.
 *
 * Why: the user asked for it (user, 2026-12-04: "a new module called DISTRIBUTION … it takes in a single n channel
 * wide stream and makes n copies … so 8 `outs` … with new names … they are really the same stream … but with new SDPs
 * over top of them").
 *
 * Used by: src/app.ts (DistributionView).
 */

import { patchRack } from '../../src/modules/rack-patch';
import { registerApiHover, type ApiTarget } from '../../src/app/api-hover';
import { dotName } from '../../src/views/xtm/lib/dot-name';
import { openDotMenu, dotMenuOpenFrom, closeDotMenu, type DotChoice } from '../../src/views/xtm/lib/dot-select';
import { openDotKeyboard } from '../../src/views/xtm/lib/dot-keyboard';
import { keyRefused, paintRefused } from '../../src/views/xtm/lib/refused-key';
import { distribution, OUTPUTS, type Da } from './dist';

/** The ids of the rack: DA, DA.2 … DA.10. */
export const DA_IDS = Array.from({ length: 10 }, (_, index) => (index ? `DA.${index + 1}` : 'DA'));

/** Escapes text for HTML (HyperText Markup Language). */
const escapeHtml = (text: unknown): string =>
  String(text ?? '').replace(/[&<>"]/g, (character) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[character]!));
/** Gives the model text of an id: "DA" → "M605N", "DA.2" → "M605N 2". Why: the Tap keeps the ids DA …; the face shows the model number. */
const model = (id: string) => id.replace(/^DA/, 'M605N').replace('.', ' ');
/** The shown names of the protocols of a source. */
const PROTOCOL_NAMES: Record<string, string> = { sap: 'SAP', ravenna: 'RAVENNA', mine: 'THIS TAP' };
/** The three ANNOUNCE keys: the field, the label, and the title. */
const KEYS: [keyof Pick<Da, 'sap' | 'ravenna' | 'nmos'>, string, string][] = [
  ['sap', 'SAP', 'Announce the outputs on SAP (239.255.255.255:9875)'],
  ['ravenna', 'RAV', 'Announce the outputs on RAVENNA (Bonjour + RTSP)'],
  ['nmos', 'NMOS', 'Put the outputs on the TAP\'s NMOS node (IS-04 senders)'],
];
/** Gives the facts of the input as text: channels, rate, encoding, group and port. */
const facts = (amplifier: Da) => [amplifier.channels ? `${amplifier.channels} ch` : '', amplifier.sample_rate ? `${amplifier.sample_rate / 1000} kHz` : '', amplifier.encoding ?? '', amplifier.multicast_ip ? `${amplifier.multicast_ip}:${amplifier.port}` : ''].filter(Boolean).join(' · ');
/** Tells if an output is announced on one or more protocols. */
const live = (output: Da['outs'][number]) => output.on_sap || output.on_ravenna || output.on_nmos;

/** Draws the module of DA `id`: the input, the eight outputs and the ANNOUNCE keys. */
function moduleHtml(id: string): string {
  const amplifier = distribution.of(id);
  const idle = distribution.online ? '' : ' ir-idle';
  const inName = !distribution.online ? 'NO TAP' : amplifier.from ? (amplifier.from_name || amplifier.from) : 'NO INPUT';
  const inTitle = !distribution.online ? 'needs the Ward-Beck Audio Tap: it announces the outputs'
    : amplifier.error ?? (amplifier.from ? `${amplifier.from_name} (${PROTOCOL_NAMES[amplifier.protocol ?? ''] ?? amplifier.protocol}) · ${facts(amplifier)}` : 'Pick the stream to distribute');
  const legend = amplifier.heard && amplifier.channels ? `INPUT · ${amplifier.channels} CH${amplifier.sample_rate ? ` · ${amplifier.sample_rate / 1000} kHz` : ''}` : 'INPUT';
  // The one stream that each output is: its multicast group and port (the outputs carry no audio of their own).
  const where = amplifier.heard && amplifier.multicast_ip ? `<span class="da-where" title="${escapeHtml(`Every output is this stream: ${amplifier.multicast_ip}:${amplifier.port}`)}">${dotName(amplifier.multicast_ip, 11, '', 'green')}${dotName(`PORT ${amplifier.port}`, 11, '', 'green')}</span>` : '';
  const outputs = amplifier.outs.slice(0, OUTPUTS).map((output) => {
    const why = output.double ?? output.error ?? (live(output) ? `announced on ${[output.on_sap && 'SAP', output.on_ravenna && 'RAVENNA', output.on_nmos && 'NMOS'].filter(Boolean).join(', ')}` : output.on ? (amplifier.from ? 'not announced yet' : 'no input') : 'off');
    return `<div class="da-row${live(output) ? ' da-live' : ''}">
      <i class="da-lamp${live(output) ? ' lit' : ''}" aria-hidden="true"></i>
      <span class="da-name" data-da-name="${id}" data-da-out="${output.out}" role="button" tabindex="0" title="${escapeHtml(`OUT ${output.out}: ${output.name} (${why}). Click to name it`)}">${dotName(output.name, 8, '', live(output) ? 'green' : 'red')}</span>
      <button type="button" class="wbs-key${output.on ? ' active' : ''}" data-da-on="${id}" data-da-out="${output.out}" aria-pressed="${output.on}" title="${escapeHtml(`OUT ${output.out} ${output.on ? 'on' : 'off'}`)}">${output.out}</button>
    </div>`;
  }).join('');
  const keys = KEYS.map(([field, label, title]) => `<button type="button" class="wbs-key${amplifier[field] ? ' active' : ''}" data-da-key="${id}" data-da-k="${field}" aria-pressed="${amplifier[field]}" title="${escapeHtml(title)}">${label}</button>`).join('');
  return `<section class="wbs-mod ir-mod da-mod" data-da="${id}" data-rack-units="1" aria-label="${escapeHtml(`${model(id)} Distribution`)}">
    <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>${escapeHtml(model(id))}</span></div>
    <div class="wbs-mod-does">Distribution</div>
    <div class="wbs-mod-grp da-in${idle}" data-title="${escapeHtml(legend)}">
      <span class="da-src" data-da-src="${id}" role="button" tabindex="0" title="${escapeHtml(inTitle)}">${dotName(inName, 8, '', distribution.online && amplifier.heard ? 'green' : 'red')}</span>
      ${where}
    </div>
    <div class="wbs-mod-grp da-outs${idle}" data-title="OUTPUTS">${outputs}</div>
    <div class="wbs-mod-grp${idle}" data-title="ANNOUNCE"><div class="wbs-keys" style="--wbs-keys:3">${keys}</div></div>
  </section>`;
}

/** The DISTRIBUTION view: draws the ten DAs and handles the picks, keys and names. Why: src/app.ts builds each view through one class with `build()`. */
export class DistributionView {
  constructor(private element: HTMLElement) {}

  /** Draws the rack and adds the listeners and the API (Application Programming Interface) hover cards. */
  build(): this {
    distribution.onChange(() => this.render());
    distribution.watch(this.element); // Lazy: polls only while on the screen.
    this.render();
    this.element.addEventListener('click', (clickEvent) => this.click(clickEvent));
    this.element.addEventListener('keydown', (keyEvent) => { if ((keyEvent.key === 'Enter' || keyEvent.key === ' ') && (keyEvent.target as HTMLElement).matches('[data-da-src], [data-da-name]')) this.click(keyEvent); });
    registerApiHover((hovered) => this.apiOf(hovered));
    return this;
  }

  /** Draws the rack again, but not while a list or the keyboard is open. */
  private render(): void {
    if (document.querySelector('.dm-menu, .dm-kbd-back')) return; // A list or the keyboard open on a screen stops the draw.
    // Only the modules that changed are drawn again (src/modules/rack-patch.ts).
    patchRack(this.element, `<div class="wbs-bay ir-bay da-bay">${DA_IDS.map(moduleHtml).join('')}</div>`);
    // TEST MODE (Tap #10): the refused keys keep their yellow alarm until the Tap refuses nothing.
    paintRefused(this.element, distribution.online ? distribution.refused : undefined);
  }

  /** Handles a click (or ENTER / space) on a screen or key: the source list, the keyboard, an output switch or an ANNOUNCE key. */
  private click(clickEvent: Event): void {
    const target = clickEvent.target as HTMLElement;
    const sourceScreen = target.closest<HTMLElement>('[data-da-src]');
    if (sourceScreen) {
      clickEvent.preventDefault();
      if (dotMenuOpenFrom(sourceScreen)) { closeDotMenu(); return; }
      if (!distribution.online) return;
      const id = sourceScreen.dataset.daSrc!;
      const choices: DotChoice[] = [{ value: '', label: 'NO INPUT' }, ...distribution.sources.map((source) => ({
        value: source.key, label: `${source.name}${source.channels ? ` (${source.channels})` : ''}`, group: PROTOCOL_NAMES[source.protocol] ?? source.protocol.toUpperCase(),
        title: [source.multicast_ip && `${source.multicast_ip}:${source.port}`, source.sample_rate && `${source.sample_rate / 1000} kHz`].filter(Boolean).join(' · '),
      }))];
      openDotMenu(sourceScreen, choices, distribution.of(id).from, (picked) => distribution.set(id, { from: picked }, this.refusedAt(`[data-da-src="${id}"]`)), undefined, `${model(id)} input`);
      return;
    }
    const nameScreen = target.closest<HTMLElement>('[data-da-name]');
    if (nameScreen) {
      clickEvent.preventDefault();
      if (!distribution.online) return;
      const id = nameScreen.dataset.daName!, out = +nameScreen.dataset.daOut!;
      const output = distribution.of(id).outs[out - 1];
      openDotKeyboard({
        title: `${model(id)} OUT ${out}`, value: output?.named ? output.name : '', max: 24,
        words: Object.values(distribution.amplifiers).flatMap((amplifier) => amplifier.outs.filter((output) => output.named).map((output) => output.name)),
        done: (name) => { distribution.set(id, { out, name }); },
      });
      return;
    }
    const on = target.closest<HTMLElement>('button[data-da-on]');
    if (on) {
      const id = on.dataset.daOn!, out = +on.dataset.daOut!;
      distribution.set(id, { out, on: !distribution.of(id).outs[out - 1]?.on }, this.refusedAt(`button[data-da-on="${id}"][data-da-out="${out}"]`));
      return;
    }
    const key = target.closest<HTMLElement>('button[data-da-key]');
    if (key) {
      const id = key.dataset.daKey!, field = key.dataset.daK as 'sap' | 'ravenna' | 'nmos';
      distribution.set(id, { [field]: !distribution.of(id)[field] }, this.refusedAt(`button[data-da-key="${id}"][data-da-k="${field}"]`));
    }
  }

  /** Gives the callback that puts the yellow dot alarm on key `sel` when the Tap refuses its change. Why: TEST MODE off (Tap #10). */
  private refusedAt(selector: string): (why: string) => void {
    return (why) => keyRefused(this.element, selector, why);
  }

  /** Gives the Audio Tap call of a DA control, for the card that a resting pointer opens (src/app/api-hover.ts). */
  private apiOf(element: Element): ApiTarget | null {
    if (!this.element.contains(element)) return null;
    const target = element as HTMLElement;
    const id = target.dataset?.daSrc ?? target.dataset?.daName ?? target.dataset?.daOn ?? target.dataset?.daKey;
    if (!id) return null;
    const amplifier = distribution.of(id);
    const module = `${model(id)} Distribution`;
    const does = 'One stream, any width, announced again as eight outputs: the same multicast under new SDPs (own name, own session)';
    const at = (body: Record<string, unknown>, control: string, value: string, range: string, read: string): ApiTarget =>
      ({ module, does, control, value, range, method: 'POST', path: '/api/dist', body: { id, ...body }, read: `/api/dist → das["${id}"]${read}` });
    if (target.dataset.daSrc) return at({ from: amplifier.from || '<source key>' }, 'INPUT', amplifier.from_name || 'nothing', 'a key from GET /api/dist → sources; "" nothing', '.from');
    const out = +(target.dataset.daOut ?? 0);
    const output = amplifier.outs[out - 1];
    if (target.dataset.daName && output) return at({ out, name: output.name }, `OUT ${out} name`, output.name, 'text, up to 64; "" the default', `.outs[${out - 1}].name`);
    if (target.dataset.daOn && output) return at({ out, on: !output.on }, `OUT ${out}`, output.on ? 'on' : 'off', 'true | false', `.outs[${out - 1}].on`);
    const field = target.dataset.daK as 'sap' | 'ravenna' | 'nmos' | undefined;
    if (field) return at({ [field]: !amplifier[field] }, field === 'ravenna' ? 'RAVENNA' : field.toUpperCase(), String(amplifier[field]), 'true | false', `.${field}`);
    return null;
  }
}
