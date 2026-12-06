// The script of the panel of the Arauto hub. It only helps the screen: every step of a guide
// is a page of the hub and works without it. It writes markup only when it swaps a live region for
// the same region of the same page asked again (see the end of this comment), never reads a cookie and
// never talks to anything but the clipboard of whoever clicks and, for a passkey, the panel
// itself and the browser. It has no sentence of its own: what it says comes from the page, in
// the language of the page. On the pages of the lists it also asks the same page again every few
// seconds and swaps the content of the regions marked `data-live`: no permanent connection.
(function () {
  'use strict';
  var root = document.documentElement;
  root.classList.add('js');

  // How long the mascot dances before the block shows.
  var PREPARING_MS = 3200;

  function two(n) { return (n < 10 ? '0' : '') + n; }
  function clock(seconds) { return two(Math.floor(seconds / 60)) + ':' + two(seconds % 60); }

  // The absolute times of the panel: the hub writes each one in UTC; this shows it in the zone of
  // the browser, with its offset for that instant, and keeps the UTC text as the title. Text only.
  function localTimes(scope) {
    if (!window.Intl || !Intl.DateTimeFormat) return;
    var format = new Intl.DateTimeFormat('en-US', {
      year: 'numeric', month: '2-digit', day: '2-digit',
      hour: '2-digit', minute: '2-digit', hourCycle: 'h23', numberingSystem: 'latn'
    });
    if (!format.formatToParts) return;
    Array.prototype.forEach.call(scope.querySelectorAll('time[datetime]'), function (node) {
      if (node.hasAttribute('data-local')) return;
      var at = new Date(node.getAttribute('datetime'));
      if (isNaN(at.getTime())) return;
      var part = {};
      format.formatToParts(at).forEach(function (piece) { part[piece.type] = piece.value; });
      var offset = -at.getTimezoneOffset();
      var sign = offset < 0 ? '\u2212' : '+';
      offset = Math.abs(offset);
      node.setAttribute('title', node.textContent);
      node.textContent = part.year + '-' + part.month + '-' + part.day + ' ' + part.hour + ':' +
        part.minute + ' (UTC' + sign + two(Math.floor(offset / 60)) + ':' + two(offset % 60) + ')';
      node.setAttribute('data-local', '1');
    });
  }

  function ready(run) {
    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', run);
    else run();
  }

  // The editor of an access: what cannot be marked is greyed out, and the sentence under the
  // form says what the form means while it is filled. The pieces of the sentence come from
  // the page; the hub checks it all again on saving.
  function editor() {
    var form = document.getElementById('editor-form');
    var said = document.getElementById('editor-sentence');
    if (!form || !said) return;
    function piece(name) { return form.getAttribute('data-' + name) || ''; }
    function field(name) { return form.querySelector('input[name="' + name + '"]'); }
    var lines = parseInt(piece('lines'), 10) || 0;
    var all = form.querySelector('input[name="scope"][value="all"]');
    var read = field('read'), send = field('send'), modify = field('modify');
    var wake = field('wake'), start = field('start'), wait = field('wait');

    function update() {
      wake.disabled = !read.checked;
      if (wake.disabled) wake.checked = false;
      start.disabled = !(send.checked && all.checked);
      if (start.disabled) start.checked = false;
      wait.disabled = !wake.checked;

      var text;
      var none = !(read.checked || send.checked || modify.checked || wake.checked);
      if (!all.checked) {
        text = piece('chosen');
      } else if (none) {
        text = piece('none');
      } else {
        var seconds = parseInt(wait.value, 10);
        if (isNaN(seconds)) seconds = 0;
        var parts = [
          piece(read.checked ? 'read' : 'read-not'),
          piece(send.checked ? 'send' : 'send-not'),
          piece(modify.checked ? 'modify' : 'modify-not'),
          wake.checked ? piece('woken').split('{seconds}').join(String(seconds)) : piece('woken-not')
        ];
        if (start.checked) parts.push(piece('starts'));
        if (lines > 0) parts.push(piece('own-rules'));
        text = piece('head') + ' ' + parts.join(' · ') + '.';
      }
      said.textContent = text;
    }

    form.addEventListener('change', update);
    form.addEventListener('input', update);
    update();
  }

  // A passkey: the script asks the panel for the challenge, hands it to the browser, and
  // sends what the browser answers in the field of the form. The hub checks all of it; this
  // only carries it. Nothing of it is kept here.
  function passkey(form) {
    var said = form.querySelector('[role="status"]');
    var field = form.querySelector('input[name="credential"]');
    var button = form.querySelector('button[type="submit"]');
    var creates = form.getAttribute('data-passkey') === 'create';
    var keys = window.PublicKeyCredential;
    var parse = keys && (creates ? keys.parseCreationOptionsFromJSON : keys.parseRequestOptionsFromJSON);
    function say(name) { if (said) said.textContent = form.getAttribute('data-' + name) || ''; }

    form.addEventListener('submit', function (event) {
      event.preventDefault();
      if (!parse || !navigator.credentials || !window.fetch) { say('unsupported'); return; }
      button.disabled = true;
      say('waiting');
      fetch(form.getAttribute('data-start'), { method: 'POST', credentials: 'same-origin' })
        .then(function (answer) {
          if (answer.status === 401) {
            // The panel session is gone (the hub restarted, or the code was replaced): send the
            // form with no credential, and the hub answers with the page that says so.
            var gone = new Error('ended');
            gone.leaving = true;
            HTMLFormElement.prototype.submit.call(form);
            throw gone;
          }
          if (answer.status === 429) {
            var busy = new Error('busy');
            busy.busy = true;
            throw busy;
          }
          if (!answer.ok) throw new Error('refused');
          return answer.json();
        })
        .then(function (options) {
          var asked = { publicKey: parse.call(keys, options.publicKey || options) };
          return creates ? navigator.credentials.create(asked) : navigator.credentials.get(asked);
        })
        .then(function (credential) {
          field.value = JSON.stringify(credential.toJSON());
          // Not `requestSubmit`: this handler must not run again.
          HTMLFormElement.prototype.submit.call(form);
        })
        .catch(function (error) {
          if (error && error.leaving) return;
          button.disabled = false;
          if (error && error.busy) { say('busy'); return; }
          // The person closed the dialog of the browser, or it took too long: say that, and
          // that trying again is enough. Anything else is a refusal.
          var name = error && error.name;
          say(name === 'NotAllowedError' || name === 'AbortError' ? 'cancelled' : 'failed');
        });
    });
  }

  ready(function () {
    Array.prototype.forEach.call(document.querySelectorAll('form[data-passkey]'), passkey);
  });

  // The lists refresh by themselves: every REFRESH_EVERY_MS the page is asked again, and what is
  // inside the regions marked `data-live` is swapped, so a Hermes that connects shows without
  // F5. The hub does not count this request as use of the panel session (the header below), so
  // a tab nobody touches still ends at the idle time. Nothing in the regions is enhanced by
  // this script: there is nothing to bind again after a swap.
  var REFRESH_EVERY_MS = 5000;

  function liveLists() {
    if (!window.fetch || !window.DOMParser) return;
    if (!document.querySelector('[data-live]') || document.querySelector('.modal')) return;
    var asking = false;
    var ended = false;

    function swap(text) {
      // The org chart sets this while the admin has a draft: nothing is swapped under it.
      if (root.hasAttribute('data-hold')) return;
      var next = new DOMParser().parseFromString(text, 'text/html');
      if (next.querySelector('.modal') || !next.querySelector('[data-live]')) return;
      Array.prototype.forEach.call(document.querySelectorAll('[data-live]'), function (region) {
        var fresh = region.id ? next.getElementById(region.id) : null;
        if (!fresh || fresh.innerHTML === region.innerHTML) return;
        // Do not pull a control from under the keyboard.
        var focused = document.activeElement;
        if (focused && focused !== document.body && region.contains(focused)) return;
        region.innerHTML = fresh.innerHTML;
        localTimes(region);
      });
    }

    function ask() {
      if (root.hasAttribute('data-hold')) return;
      if (ended || asking || document.hidden) return;
      asking = true;
      fetch(location.pathname + location.search, {
        credentials: 'same-origin',
        cache: 'no-store',
        redirect: 'manual',
        headers: { 'X-Arauto-Refresh': '1' }
      })
        .then(function (answer) {
          if (answer.type === 'opaqueredirect') {
            // The panel session ended: show the entry page, not a stale list.
            ended = true;
            location.reload();
            return null;
          }
          return answer.status === 200 ? answer.text() : null;
        })
        .then(function (text) { if (text !== null && !ended) swap(text); })
        .catch(function () { /* the hub may be restarting: try again at the next tick */ })
        .then(function () { asking = false; });
    }

    setInterval(ask, REFRESH_EVERY_MS);
    document.addEventListener('visibilitychange', function () {
      if (!document.hidden) ask();
    });
  }

  ready(liveLists);
  ready(function () { localTimes(document); });

  ready(function () {
    var guide = document.getElementById('guide');
    if (!guide) return;

    // The time left of an invite or of a request, counted down on the screen. The deadline
    // itself is the one of the hub: this is only what the admin sees.
    Array.prototype.forEach.call(guide.querySelectorAll('[data-seconds]'), function (node) {
      var left = parseInt(node.getAttribute('data-seconds'), 10);
      if (isNaN(left) || left < 0) return;
      node.textContent = clock(left);
      setInterval(function () {
        left = Math.max(0, left - 1);
        node.textContent = clock(left);
      }, 1000);
    });

    editor();

    var block = document.getElementById('guide-block');
    if (guide.classList.contains('preparing')) {
      var title = document.getElementById('guide-preparing');
      if (title) title.focus();
      setTimeout(function () {
        guide.classList.remove('preparing');
        if (block) block.focus();
      }, PREPARING_MS);
    }
    if (!block) return;

    var said = document.getElementById('guide-copied');

    // A block of text that copies itself when it is clicked: the sentence, and the command
    // behind it. Both say the same thing when they are copied.
    function copyable(block, text) {
      block.setAttribute('role', 'button');
      block.setAttribute('tabindex', '0');

      function done(copied) {
        block.classList.remove('copied');
        void block.offsetWidth; // the animation starts again at every click
        block.classList.add('copied');
        if (said) {
          said.textContent = guide.getAttribute(copied ? 'data-copied' : 'data-selected') || '';
          said.hidden = false;
        }
        if (!copied) {
          var range = document.createRange();
          range.selectNodeContents(text);
          var selection = window.getSelection();
          selection.removeAllRanges();
          selection.addRange(range);
        }
        guide.classList.add('was-copied');
      }

      function copy() {
        var write = navigator.clipboard && navigator.clipboard.writeText;
        if (!write) { done(false); return; }
        // A browser that does not answer in 0.8 s leaves the text selected, to copy by hand.
        var answered = false;
        setTimeout(function () { if (!answered) { answered = true; done(false); } }, 800);
        navigator.clipboard.writeText(text.textContent).then(
          function () { if (!answered) { answered = true; done(true); } },
          function () { if (!answered) { answered = true; done(false); } });
      }

      block.addEventListener('click', copy);
      block.addEventListener('keydown', function (event) {
        if (event.key === 'Enter' || event.key === ' ') {
          event.preventDefault();
          copy();
        }
      });
    }

    copyable(block, document.getElementById('guide-text'));
    var command = document.getElementById('guide-command-block');
    if (command) copyable(command, document.getElementById('guide-command'));
  });

  // The guide of the official engine: the focus goes to the title of its window, and Esc
  // closes it the way its close link does (the progress is kept on the hub). While the window
  // that asks before the move is open over it (the guide is inert then), the focus goes to the
  // title of that window and Esc is its "Go back", which returns to "Start the move".
  ready(function () {
    var guide = document.getElementById('guide');
    if (!guide || !guide.classList.contains('wide')) return;
    var asking = document.querySelector('.modal.over-3') || document.querySelector('.modal.over-2');
    if (asking) {
      var askingTitle = asking.querySelector('h2');
      if (askingTitle) askingTitle.focus();
      var back = asking.querySelector('a.close');
      document.addEventListener('keydown', function (event) {
        if (event.key === 'Escape' && back) back.click();
      });
      return;
    }
    // Back from that window, the address names the button (#start-move): it takes the focus.
    var start = document.querySelector('#start-move:target');
    var title = document.getElementById('guide-title');
    if (start) start.focus();
    else if (title) title.focus();
    var close = guide.querySelector('a.close');
    document.addEventListener('keydown', function (event) {
      if (event.key === 'Escape' && close) close.click();
    });
  });

  // A Copy button beside a value of the guide of the official engine: it copies the text of
  // the element it names; a browser that cannot copy leaves the text selected, to copy by hand.
  ready(function () {
    Array.prototype.forEach.call(document.querySelectorAll('button[data-copy]'), function (button) {
      var text = document.getElementById(button.getAttribute('data-copy'));
      if (!text) return;
      function select() {
        var range = document.createRange();
        range.selectNodeContents(text);
        var selection = window.getSelection();
        selection.removeAllRanges();
        selection.addRange(range);
      }
      button.addEventListener('click', function () {
        var write = navigator.clipboard && navigator.clipboard.writeText;
        if (!write) { select(); return; }
        navigator.clipboard.writeText(text.textContent).then(function () {
          button.classList.add('copied');
        }, select);
      });
    });
  });

  // The window of the role of a number (decision 0058): the radios show or hide the Hermes, the
  // list of telephones and "Show steps", the list is counted as it is typed, and Save stays off
  // while the window says what is already saved (`data-cur*`). Choosing both uses on a number whose list is empty offers the telephones the Hermes
  // tab has for that Hermes (decision 0058, P1): they are only typed into the field, and nothing
  // is written before the window that asks. It has no sentence of its own: the count line and the
  // hints carry the sentences they say, in the language of the page, in the attributes
  // `data-say*`. The hub checks everything again on the save.
  ready(function () {
    var form = document.getElementById('r-form');
    var save = document.getElementById('r-save');
    if (!form || !save) return;
    var sub = document.getElementById('r-sub');
    var area = document.getElementById('r-tels');
    var count = document.getElementById('r-count');
    var current = save.getAttribute('data-cur');
    var official = save.getAttribute('data-official') === '1';
    var max = 16;
    var herm = document.getElementById('r-herm');
    var note = document.getElementById('r-prefill');
    var flag = document.getElementById('r-prefilled');
    var stepsHint = document.getElementById('r-steps-hint');
    var steps = document.getElementById('r-steps');
    var savedHermes = save.getAttribute('data-cur-hermes');
    var savedSteps = save.getAttribute('data-cur-steps') === '1';
    var savedList = telephones(save.getAttribute('data-cur-list'));
    // The list was typed (or saved): it is never replaced.
    var touched = !!area && area.value.trim() !== '' && !(flag && flag.value === '1');
    var filled = !!flag && flag.value === '1';

    function lines() {
      if (!area) return 0;
      return area.value.split('\n').filter(function (line) { return line.trim() !== ''; }).length;
    }
    // The list as a set: neither the order nor the way a telephone is spaced changes it.
    function telephones(text) {
      return (text || '').split('\n')
        .map(function (line) { return line.replace(/[\s().-]/g, ''); })
        .filter(function (line, at, all) { return line !== '' && all.indexOf(line) === at; })
        .sort()
        .join('\n');
    }
    function say(template, values) {
      return (template || '').replace(/\{(\w+)\}/g, function (whole, key) {
        return Object.prototype.hasOwnProperty.call(values, key) ? String(values[key]) : whole;
      });
    }
    function picked() {
      var chosen = form.querySelector('input[name="role"]:checked');
      return chosen ? chosen.value : current;
    }
    function describe(n) {
      if (!count) return;
      var kind = '';
      var text;
      if (n === 0) { kind = 'none'; text = count.getAttribute('data-say-none'); }
      else if (n > max) { kind = 'over'; text = say(count.getAttribute('data-say-over'), { n: n, k: n - max }); }
      else if (n === max) { kind = 'full'; text = count.getAttribute('data-say-full'); }
      else { text = say(count.getAttribute('data-say-n'), { n: n }); }
      count.className = 'count' + (kind ? ' ' + kind : '');
      count.textContent = text;
      if (area) area.setAttribute('aria-invalid', kind === 'over' ? 'true' : 'false');
    }
    function name() {
      return herm ? herm.value : '';
    }
    function hint() {
      if (!stepsHint) return;
      var template = stepsHint.getAttribute('data-say');
      if (template) stepsHint.textContent = say(template, { hermes: name() });
    }
    function offer() {
      // Only an empty list that nobody typed in, and only for both uses.
      if (!area || !herm || touched) return;
      var option = herm.options[herm.selectedIndex];
      var start = option ? option.getAttribute('data-prefill') : null;
      if (picked() === 'both' && start && (area.value.trim() === '' || filled)) {
        area.value = start;
        filled = true;
        if (flag) flag.value = '1';
        if (note) {
          note.textContent = say(note.getAttribute('data-say'), { hermes: name() });
          note.hidden = false;
        }
        describe(lines());
      } else if (filled && picked() !== 'both') {
        area.value = '';
        filled = false;
        if (flag) flag.value = '';
        if (note) note.hidden = true;
        describe(lines());
      }
    }
    function update() {
      var pick = picked();
      var n = lines();
      var takes = pick === 'orders' || pick === 'both';
      if (sub) sub.hidden = !takes;
      var dirty = pick !== current || (takes && (
        name() !== savedHermes ||
        (!!steps && steps.checked) !== savedSteps ||
        telephones(area ? area.value : '') !== savedList));
      save.disabled = official || !dirty || (takes && n > max);
    }
    Array.prototype.forEach.call(form.querySelectorAll('input[name="role"]'), function (radio) {
      radio.addEventListener('change', function () { offer(); update(); });
    });
    if (herm) {
      herm.addEventListener('change', function () { hint(); offer(); update(); });
    }
    if (steps) steps.addEventListener('change', update);
    if (area) {
      area.addEventListener('input', function () {
        // Typing by hand makes the list the admin's: the note goes, and it is never refilled.
        touched = true;
        filled = false;
        if (flag) flag.value = '';
        if (note) note.hidden = true;
        describe(lines());
        update();
      });
    }
    update();
  });
  // The confirmation that asks for a name typed: its button stays off until the text typed is
  // the name. The hub checks it again on the server.
  ready(function () {
    Array.prototype.forEach.call(document.querySelectorAll('input[data-must-match]'), function (input) {
      var button = input.form && input.form.querySelector('button[data-needs-match]');
      if (!button) return;
      function update() { button.disabled = input.value.trim() !== input.getAttribute('data-must-match'); }
      input.addEventListener('input', update);
      update();
    });
  });
})();
