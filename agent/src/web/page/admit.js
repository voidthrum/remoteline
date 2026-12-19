// A new device asks to be let in: the one in control says yes or no here.
import { t } from './text.js';

const $ = (id) => document.getElementById(id);
const HERE = 'this';

export class Admit {
  constructor(viewer, on) {
    this.viewer = viewer;
    this.id = '';
    this.close();
    on($('admitYes'), 'click', () => this.answer(true));
    on($('admitNo'), 'click', () => this.answer(false));
  }

  /** What the computer says: a device asks, with these six digits. Shown as
   *  text only; it is for the person to compare with the new device's. */
  received({ id, name, address, digits }) {
    if (typeof id !== 'string' || !/^[0-9a-f]{32}$/.test(id)) return;
    // (One at a time: what is on screen is not swapped under the finger.)
    if (this.id) return;
    this.id = id;
    // (The computer lets it go after two minutes: so does the box.)
    clearTimeout(this.timer);
    this.timer = setTimeout(() => this.close(), 120000);
    $('admitWho').textContent = t('Một thiết bị mới xin vào: {0} ({1}).', String(name).slice(0, 60), String(address).slice(0, 60));
    $('admitDigits').textContent = String(digits).slice(0, 12);
    $('admit').hidden = false;
  }

  answer(accept) {
    if (this.id) this.viewer.send('AdmitAnswer', { target_id: HERE, id: this.id, accept });
    this.close();
  }

  close() {
    clearTimeout(this.timer);
    this.id = '';
    $('admit').hidden = true;
    $('admitWho').textContent = '';
    $('admitDigits').textContent = '';
  }
}
