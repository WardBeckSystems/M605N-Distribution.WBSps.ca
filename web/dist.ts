/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The client of the DAs of the DISTRIBUTION rack. The Ward-Beck Audio Tap runs them (rust/ of this repository,
 * /api/dist): one stream in, eight outputs that are the same stream, announced again under new SDPs (own name, own
 * session).
 *
 * The client polls once a second while the tab shows (there are no meters here). A change shows at once and goes to
 * the TAP. The reply gives the state of that DA from the TAP.
 *
 * Why a separate file: the TAP client is apart from the face. Used by: index.ts.
 */

import { ShownTimer } from '../../src/modules/visible-loop';
import { tapBase } from '../../src/core/tap-base';
import { refusedOf } from '../../src/views/xtm/lib/refused-key';

/** The address of the TAP. */
const DAEMON = tapBase();

/** One output of a DA, as GET /api/dist gives it. */
export interface DaOut {
  out: number; name: string; named: boolean; on: boolean;
  on_sap: boolean; on_ravenna: boolean; on_nmos: boolean;
  double: string | null; error: string | null; sdp: string | null;
}
/** One DA, as GET /api/dist gives it. */
export interface Da {
  id: string; from: string; from_name: string; heard: boolean; protocol: string | null;
  multicast_ip: string | null; port: number | null; encoding: string | null; sample_rate: number | null; channels: number | null;
  sap: boolean; ravenna: boolean; nmos: boolean; error: string | null;
  outs: DaOut[];
}
/** A stream that a DA can take, as GET /api/dist gives it. */
export interface DaSource { key: string; name: string; protocol: string; multicast_ip: string | null; port: number | null; channels: number | null; sample_rate: number | null }

/** The number of outputs of each DA. */
export const OUTPUTS = 8;

/** Makes a DA before the TAP answers: no input, eight outputs on, SAP (Session Announcement Protocol). Why: the face draws before the first answer. */
export const fresh = (id: string): Da => ({
  id, from: '', from_name: '', heard: false, protocol: null, multicast_ip: null, port: null, encoding: null, sample_rate: null, channels: null,
  sap: true, ravenna: false, nmos: false, error: null,
  outs: Array.from({ length: OUTPUTS }, (_, output) => ({ out: output + 1, name: `OUT ${output + 1}`, named: false, on: true, on_sap: false, on_ravenna: false, on_nmos: false, double: null, error: null, sdp: null })),
});

/** The poller and sender of /api/dist. Why: one client keeps one state for the view. */
class DistributionClient {
  amplifiers: Record<string, Da> = {};
  sources: DaSource[] = [];
  online = false;
  /** The Tap's `refused` from the last poll (TEST MODE off: no output goes on the wire), else null. Why: the face clears the key alarms when it is null. */
  refused: string | null = null;
  private listeners = new Set<() => void>();
  private shape = '';
  /** Polls while a view that watches shows (lazy: no polls while none shows). */
  private timer = new ShownTimer(1000, () => void this.poll());
  private busy = false;

  /** Adds a listener for a change of shape, and gives the function that removes it. */
  onChange(listener: () => void): () => void { this.listeners.add(listener); return () => this.listeners.delete(listener); }
  /** Calls each listener. */
  private emit(): void { this.listeners.forEach((listener) => listener()); }

  /** Polls while `el` (a view of this) is on the screen. More than one view can watch. */
  watch(element: Element): void { this.timer.watch(element); }

  /** Gets /api/dist once. With no answer, the state goes offline and empty. */
  async poll(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      const answer = await (await fetch(`${DAEMON}/api/dist`, { cache: 'no-store' })).json();
      this.amplifiers = answer.das ?? {};
      this.sources = answer.sources ?? [];
      this.refused = answer.refused ?? null;
      this.online = true;
    } catch {
      if (this.online) { this.online = false; this.amplifiers = {}; this.sources = []; this.shape = ''; this.emit(); }
      return;
    } finally {
      this.busy = false;
    }
    const shape = JSON.stringify([this.amplifiers, this.sources.map((source) => [source.key, source.name, source.channels]), this.refused]);
    if (shape !== this.shape) { this.shape = shape; this.emit(); }
  }

  /** Gives DA `id`, or a fresh one. */
  of(id: string): Da { return this.amplifiers[id] ?? fresh(id); }

  /**
   * Sends a change and shows it at once. Gives null, or the reason when it cannot send.
   *
   * - `onRefused`: called with the reason when the Tap refuses the change with 409 (TEST MODE off). The next poll
   *   then gives back the state of the Tap.
   *
   * Why: each pick, key and name of the face goes through here.
   */
  set(id: string, change: Partial<Record<'from' | 'sap' | 'ravenna' | 'nmos' | 'out' | 'name' | 'on', unknown>>, onRefused?: (why: string) => void): string | null {
    if (!this.online) return 'no TAP';
    const amplifier = (this.amplifiers[id] ??= fresh(id));
    if ('out' in change) {
      const output = amplifier.outs[(change.out as number) - 1];
      if (output && 'on' in change) output.on = !!change.on;
      if (output && 'name' in change) { output.name = String(change.name) || `OUT ${output.out}`; output.named = !!change.name; }
    } else {
      Object.assign(amplifier, change);
      if ('from' in change) amplifier.from_name = this.sources.find((source) => source.key === change.from)?.name ?? '';
    }
    this.shape = '';
    this.emit();
    void fetch(`${DAEMON}/api/dist`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ id, ...change }) })
      .then(async (response) => {
        if (response.ok) { this.amplifiers[id] = await response.json(); return; }
        const why = refusedOf(response.status, await response.json().catch(() => null));
        if (why) { this.refused = why; onRefused?.(why); }
      })
      .catch(() => {})
      .finally(() => { this.shape = ''; void this.poll(); });
    return null;
  }
}

/** The one client of the DAs. */
export const distribution = new DistributionClient();
