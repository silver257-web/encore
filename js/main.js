/* Encore — royalty-split calculator and demo funding view.
   Everything here runs client-side. Nothing is sent anywhere:
   no wallet is connected, no contract is deployed, no funds move.
   Calculator figures are illustrative; funding amounts are demos. */
(function () {
  "use strict";

  /* ---------- helpers ---------- */
  function $(id) { return document.getElementById(id); }

  function fmtMoney(n) {
    return "$" + n.toLocaleString("en-US", {
      minimumFractionDigits: 2, maximumFractionDigits: 2
    });
  }

  function fmtInt(n) {
    return Math.round(n).toLocaleString("en-US");
  }

  function showErr(el, msg) {
    if (!msg) { el.hidden = true; el.textContent = ""; return; }
    el.hidden = false;
    el.textContent = msg;
  }

  function numOf(el) {
    var v = parseFloat(el.value);
    return isNaN(v) ? 0 : v;
  }

  /* ================= ROYALTY CALCULATOR ================= */
  var streamsEl = $("streams");
  var rateEl = $("rate");
  var artistEl = $("splitArtist");
  var producersEl = $("splitProducers");
  var backersEl = $("splitBackers");

  function readSplits() {
    return {
      artist: numOf(artistEl),
      producers: numOf(producersEl),
      backers: numOf(backersEl)
    };
  }

  function splitTotal(splits) {
    return splits.artist + splits.producers + splits.backers;
  }

  function updateCalculator() {
    var streams = numOf(streamsEl);
    var rate = numOf(rateEl);
    var splits = readSplits();
    var total = splitTotal(splits);

    var err = $("calcErr");
    var results = $("calcResults");
    var row = $("splitTotalRow");
    var state = $("splitTotalState");

    $("splitTotal").textContent = String(total) + "%";
    [artistEl, producersEl, backersEl].forEach(function (el) {
      el.classList.remove("input-err");
    });
    row.classList.remove("is-ok", "is-bad");

    if (streams < 0 || rate < 0) {
      showErr(err, "Streams and the per-stream rate can\u2019t be negative.");
      results.classList.add("is-blocked");
      return;
    }

    if (total !== 100) {
      row.classList.add("is-bad");
      [artistEl, producersEl, backersEl].forEach(function (el) {
        el.classList.add("input-err");
      });
      if (total < 100) {
        state.textContent = "\u2014 " + (100 - total) + "% still to assign";
        showErr(err, "Splits must total exactly 100% \u2014 they currently total " + total + "%. Add the missing " + (100 - total) + "% before payouts can be shown.");
      } else {
        state.textContent = "\u2014 " + (total - 100) + "% over 100%";
        showErr(err, "Splits must total exactly 100% \u2014 they currently total " + total + "%. Reduce a share by " + (total - 100) + "% before payouts can be shown.");
      }
      results.classList.add("is-blocked");
      return;
    }

    showErr(err, null);
    row.classList.add("is-ok");
    state.textContent = "Splits total 100% \u2014 payouts live";
    results.classList.remove("is-blocked");

    var revenue = streams * rate;
    $("totalRevenue").textContent = fmtMoney(revenue);
    $("rateEcho").textContent = fmtInt(streams);
    $("rateEchoVal").textContent = rate.toFixed(4);

    $("pctArtist").textContent = splits.artist + "%";
    $("pctProducers").textContent = splits.producers + "%";
    $("pctBackers").textContent = splits.backers + "%";
    $("payArtist").textContent = fmtMoney(revenue * splits.artist / 100);
    $("payProducers").textContent = fmtMoney(revenue * splits.producers / 100);
    $("payBackers").textContent = fmtMoney(revenue * splits.backers / 100);

    $("barArtist").style.width = splits.artist + "%";
    $("barProducers").style.width = splits.producers + "%";
    $("barBackers").style.width = splits.backers + "%";
  }

  [streamsEl, rateEl, artistEl, producersEl, backersEl].forEach(function (el) {
    el.addEventListener("input", updateCalculator);
    el.addEventListener("change", updateCalculator);
  });

  /* ================= FUNDING VIEW (DEMO) ================= */
  var releases = [
    {
      title: "Midnight Static",
      artist: "NOVA REY",
      genre: "Alt-pop",
      cover: "cover-coral",
      goal: 8000,
      raised: 5240,
      backers: 312
    },
    {
      title: "Golden Hour Drive",
      artist: "The Marlowes",
      genre: "Indie rock",
      cover: "cover-amber",
      goal: 12000,
      raised: 9860,
      backers: 487
    },
    {
      title: "Paper Lanterns",
      artist: "June Calloway",
      genre: "Folk",
      cover: "cover-teal",
      goal: 5000,
      raised: 1475,
      backers: 96
    }
  ];

  var NOTE_SVG = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3v10.55A4 4 0 1 0 14 17V7h4V3h-6z"/></svg>';

  function pctFunded(r) {
    return Math.min(100, Math.round(r.raised / r.goal * 100));
  }

  function renderReleases() {
    var grid = $("fundGrid");
    grid.innerHTML = "";
    releases.forEach(function (r, i) {
      var card = document.createElement("article");
      card.className = "card release-card";

      var cover = document.createElement("div");
      cover.className = "release-cover " + r.cover;
      cover.innerHTML = NOTE_SVG;
      var tag = document.createElement("span");
      tag.className = "cover-tag";
      tag.textContent = "Demo release";
      cover.appendChild(tag);
      card.appendChild(cover);

      var body = document.createElement("div");
      body.className = "release-body";

      var h = document.createElement("h3");
      h.textContent = "\u201C" + r.title + "\u201D";
      body.appendChild(h);

      var artist = document.createElement("p");
      artist.className = "release-artist";
      artist.textContent = r.artist + " \u00B7 " + r.genre;
      body.appendChild(artist);

      var stats = document.createElement("div");
      stats.className = "release-stats";
      stats.innerHTML =
        '<div class="stat"><b>$' + fmtInt(r.raised) + '</b><span>raised</span></div>' +
        '<div class="stat"><b>$' + fmtInt(r.goal) + '</b><span>goal</span></div>' +
        '<div class="stat"><b>' + fmtInt(r.backers) + '</b><span>backers</span></div>';
      body.appendChild(stats);

      var bar = document.createElement("div");
      bar.className = "progress";
      var fill = document.createElement("span");
      fill.style.width = pctFunded(r) + "%";
      fill.setAttribute("data-fill", String(i));
      bar.appendChild(fill);
      body.appendChild(bar);

      var label = document.createElement("p");
      label.className = "progress-label";
      label.innerHTML = "<strong>" + pctFunded(r) + "% funded</strong> \u00B7 $" +
        fmtInt(r.goal - r.raised) + " to go";
      label.setAttribute("data-label", String(i));
      body.appendChild(label);

      var backRow = document.createElement("div");
      backRow.className = "back-row";
      var field = document.createElement("div");
      var lab = document.createElement("label");
      lab.setAttribute("for", "backAmt" + i);
      lab.textContent = "Back this release (USDC)";
      var input = document.createElement("input");
      input.id = "backAmt" + i;
      input.type = "number";
      input.min = "1";
      input.step = "1";
      input.value = "25";
      input.setAttribute("aria-label", "Backing amount in USDC for " + r.title);
      field.appendChild(lab);
      field.appendChild(input);
      backRow.appendChild(field);

      var btn = document.createElement("button");
      btn.type = "button";
      btn.className = "btn";
      btn.textContent = "Back this release";
      btn.setAttribute("data-back", String(i));
      btn.addEventListener("click", function () {
        backRelease(i);
      });
      backRow.appendChild(btn);
      body.appendChild(backRow);

      var msg = document.createElement("p");
      msg.className = "back-msg";
      msg.id = "backMsg" + i;
      msg.setAttribute("aria-live", "polite");
      body.appendChild(msg);

      card.appendChild(body);
      grid.appendChild(card);
    });
  }

  function backRelease(i) {
    var r = releases[i];
    var input = $("backAmt" + i);
    var msg = $("backMsg" + i);
    var amount = parseFloat(input.value);

    if (isNaN(amount) || amount <= 0) {
      msg.textContent = "Enter an amount above 0 USDC to back this release.";
      msg.style.color = "var(--err)";
      input.classList.add("input-err");
      input.focus();
      return;
    }
    input.classList.remove("input-err");
    msg.style.color = "";

    r.raised += amount;
    r.backers += 1;

    var card = input.closest(".release-card");
    var stats = card.querySelectorAll(".release-stats .stat b");
    stats[0].textContent = "$" + fmtInt(r.raised);
    stats[2].textContent = fmtInt(r.backers);
    card.querySelector(".progress span").style.width = pctFunded(r) + "%";
    var label = card.querySelector(".progress-label");
    var remaining = r.goal - r.raised;
    label.innerHTML = remaining > 0
      ? "<strong>" + pctFunded(r) + "% funded</strong> \u00B7 $" + fmtInt(remaining) + " to go"
      : "<strong>Fully funded \u2014 " + pctFunded(r) + "%</strong> \u00B7 goal reached";

    msg.textContent = "Demo backing recorded: $" + fmtInt(amount) +
      " USDC added \u2014 " + fmtInt(r.backers) + " backers, $" + fmtInt(r.raised) +
      " raised. No real funds moved.";
    input.value = "25";
  }

  renderReleases();
  updateCalculator();
})();
