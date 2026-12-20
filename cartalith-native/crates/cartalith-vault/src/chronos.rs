//! Authored, dated events read out of a note's ` ```chronos ` code blocks
//! (`STORY_PLANNING_SCOPE.md` §3, SP-3; `LARGE_ITEM_RULINGS.md` Ruling AM).
//!
//! **The syntax is the Chronos Timeline Obsidian plugin's, exactly, on
//! purpose.** The owner ruled (2026-09-23) that a settlement's authored
//! history lives in its ordinary vault note as a `chronos` fenced block, so
//! the same note opened in Obsidian with that plugin installed draws a
//! working timeline with no Cartalith involvement. A variant of the syntax
//! would break that for free, so none is accepted or invented here:
//!
//! ```text
//! - [Date~Date] #Color {Group Name} Event Name | Description    event
//! @ [Date~Date] #Color {Group Name} Period Name                 period
//! * [Date] Point Name | Description                             point
//! = [Date] Marker Name                                          marker
//! ```
//!
//! All four share one grammar (only the leading symbol differs), so all four
//! are read: rejecting `* [1200] Siege` would make valid Chronos show nothing
//! here. `> ORDERBY …`/`> DEFAULTVIEW …` flags and `#` comment lines are
//! valid Chronos that describe a *view*, not an event, and are passed over
//! without complaint.
//!
//! **Dates keep their year, month and day; nothing finer.** Chronos accepts
//! `YYYY-MM-DDThh:mm:ss` with only `YYYY` required. Until 2026-09-23 this
//! reader kept the year alone (`STORY_PLANNING_SCOPE.md` §5's "no finer
//! clock", written for authored events, which do not need one). SP-2 does
//! need one -- a journey is weeks long and the Timeline's year cannot place a
//! party along it -- and Ruling AO (`LARGE_ITEM_RULINGS.md`) ruled that the
//! finer grain is *this* date, not a second date system. So [`Event`] now
//! also carries a [`MonthDay`] (`start_md`/`end_md`), **absent unless the
//! source wrote a month that exists in [`MONTH_DAYS`]'s calendar**: a
//! year-only line reads exactly as it always did, and a month or day this
//! calendar has no room for (`-02-29`, `-13`) still reads as its bare year --
//! the loose acceptance this reader has always had -- rather than being
//! refused. The time of day is still validated loosely and dropped.
//! Negative years (`[-300~250]`) are valid Chronos and read as-is.
//!
//! **The calendar** ([`MONTH_DAYS`]) is a disclosed choice, not a finding:
//! twelve months of the Gregorian lengths with February fixed at 28 days, so
//! every year is exactly 365 days and there is no leap year. The reference
//! HTML has no calendar object; it treats a year as 365 days everywhere it
//! counts days (`restCadence`/layover caps at 365, the food-demand `*365*2`,
//! `jpSeasonAt`'s day-offset season walk). The owner's own vault (EBSS,
//! checked 2026-09-23) writes bare years and one `YYYY-MM` and names no
//! months or month lengths, so there was no in-world calendar to match.
//!
//! **A note is hand-edited free text, so nothing here fails.** A line that
//! does not parse is returned in [`Chronos::skipped`] with its text, rather
//! than aborting the block — one typo must not blank a settlement's history,
//! and it must not vanish silently either.
//!
//! **Writing** (the owner's 2026-09-23 follow-up: *"even when using input
//! fields it should add the syntax accordingly"*): [`to_line`] is the inverse
//! of [`parse_line`] and refuses any value that would not read back
//! identically; [`append_line`] puts a line into a note's block, creating the
//! block if there is none. `VaultSession::add_chronos_event` is the hash-guarded
//! caller. New lines are **appended, never sorted in**: Chronos does not
//! assume source order (that is what its `> ORDERBY` flag is for) and this
//! port's reader sorts by year itself, so an insertion sort would only
//! reorder the author's own lines for nothing.

/// Which of Chronos' four item types a line is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `-`
    Event,
    /// `@` — a background span.
    Period,
    /// `*`
    Point,
    /// `=`
    Marker,
}

impl Kind {
    /// The lowercase Chronos vocabulary word for this kind, as used in
    /// user-facing prose (never in the written syntax, which uses the
    /// leading symbol).
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Event => "event",
            Kind::Period => "period",
            Kind::Point => "point",
            Kind::Marker => "marker",
        }
    }
}

/// One parsed line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub kind: Kind,
    pub start: i64,
    /// `Some` only for a `[a~b]` range.
    pub end: Option<i64>,
    /// The month (and day, if written) of `start`; `None` for a year-only
    /// date. See the module doc for when a written month is not kept.
    pub start_md: Option<MonthDay>,
    /// The same for `end`; always `None` when `end` is.
    pub end_md: Option<MonthDay>,
    /// The `#red` / `#ff8800` token without its `#`, as written.
    pub color: Option<String>,
    pub group: Option<String>,
    pub name: String,
    pub description: Option<String>,
}

/// Days in each month of this port's calendar, January first. Gregorian
/// lengths with February fixed at 28: **365 days, every year, no leap
/// year** -- the reference's own year length (see the module doc).
pub const MONTH_DAYS: [u8; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

/// The only year length there is: [`MONTH_DAYS`]' sum.
pub const DAYS_PER_YEAR: i64 = 365;

/// A Chronos date's `-MM` or `-MM-DD`, 1-based, and only ever a value that
/// exists in [`MONTH_DAYS`] -- [`MonthDay::new`] is the one constructor that
/// checks, and the reader and writer both go through it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonthDay {
    pub month: u8,
    /// `None` for a `YYYY-MM` date: the month, no particular day in it.
    pub day: Option<u8>,
}

impl MonthDay {
    /// `Some` only when `month` (and `day`, if given) exist in [`MONTH_DAYS`].
    pub fn new(month: u8, day: Option<u8>) -> Option<Self> {
        let len = *MONTH_DAYS.get(usize::from(month).checked_sub(1)?)?;
        match day {
            Some(d) if d == 0 || d > len => None,
            _ => Some(MonthDay { month, day }),
        }
    }

    /// 0-based day of the year; a month with no day counts as its first.
    pub fn day_of_year(self) -> i64 {
        let before: i64 = MONTH_DAYS[..usize::from(self.month) - 1].iter().map(|&n| i64::from(n)).sum();
        before + i64::from(self.day.unwrap_or(1)) - 1
    }

    /// The month and day a 0-based day of the year falls on; `None` outside
    /// `0..DAYS_PER_YEAR`.
    pub fn from_day_of_year(doy: i64) -> Option<Self> {
        if !(0..DAYS_PER_YEAR).contains(&doy) {
            return None;
        }
        let mut rest = doy;
        for (i, &len) in MONTH_DAYS.iter().enumerate() {
            if rest < i64::from(len) {
                return Some(MonthDay { month: i as u8 + 1, day: Some(rest as u8 + 1) });
            }
            rest -= i64::from(len);
        }
        unreachable!("MONTH_DAYS sums to DAYS_PER_YEAR")
    }
}

/// Whole days since 1 January of year 0 -- negative before it, so a signed
/// year counts the same way on both sides of zero. A year-only date is its
/// 1 January.
pub fn day_number(year: i64, md: Option<MonthDay>) -> i64 {
    year * DAYS_PER_YEAR + md.map_or(0, MonthDay::day_of_year)
}

/// [`day_number`]'s inverse: the year and its (always day-bearing) month/day.
pub fn date_of_day_number(n: i64) -> (i64, MonthDay) {
    let md = MonthDay::from_day_of_year(n.rem_euclid(DAYS_PER_YEAR)).expect("rem_euclid is in range");
    (n.div_euclid(DAYS_PER_YEAR), md)
}

/// `YYYY`, `YYYY-MM` or `YYYY-MM-DD`: the Chronos form of a date.
pub fn format_date(year: i64, md: Option<MonthDay>) -> String {
    match md {
        None => year.to_string(),
        Some(MonthDay { month, day: None }) => format!("{year}-{month:02}"),
        Some(MonthDay { month, day: Some(d) }) => format!("{year}-{month:02}-{d:02}"),
    }
}

/// Everything read from every ` ```chronos ` block in one text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Chronos {
    /// In the order written.
    pub events: Vec<Event>,
    /// Non-blank lines inside a block that are not valid Chronos, trimmed.
    pub skipped: Vec<String>,
    /// How many ` ```chronos ` blocks were found — so "no block" and "an
    /// empty block" are distinguishable.
    pub blocks: usize,
}

/// One opened code fence, as CommonMark and Obsidian read it
/// (`obsidian.md/help/syntax`, read 2026-12-20: "three or more backticks or
/// three or more tildes", "the outer code block must use more fence
/// characters ... than any inner code block", "You can also mix backticks
/// and tildes"). **The one fence reader of this crate's Chronos path**:
/// [`parse`], [`append_line`] and `timelines::detect_forms` all open and
/// close fences through it, because three hand-written copies had drifted
/// (a 4-backtick block re-wrapped in three, an unclosed block found by one
/// reader and not the other; verifier 2026-12-20,
/// `evidence/chronos-vault-check-2026-12-20/README.md`).
///
/// It never judges the *content* of a fence, only where it starts and ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Fence {
    /// `b'`'` or `b'~'`; only the same character closes it (a ``` line inside
    /// a `~~~` block is content, and the reverse).
    ch: u8,
    /// The opener's run length; a closer needs at least this many.
    len: usize,
    /// How many `>` quote markers the opener sat behind (a callout or a
    /// quote). 0 for a plain fence. Content lines are read with that many
    /// markers removed, and a line with fewer ends the container, and with
    /// it the fence (CommonMark: a fence cannot outlive its block quote).
    depth: usize,
    /// Whether the info string's first word is exactly `chronos`.
    pub(crate) chronos: bool,
}

/// What one line is, relative to an open [`Fence`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step<'a> {
    /// A content line, quote markers removed and trimmed.
    Content(&'a str),
    /// The closing fence.
    Close,
    /// The line is outside the fence's block quote: the fence ended without a
    /// closer, and this line must be read again as an ordinary line.
    Left,
}

/// `s` without a leading U+FEFF. A byte-order mark is not content: Obsidian
/// and every editor that writes one show the note without it, and
/// `str::trim` does not remove it, so a note that begins with one
/// (a first-line fence, a front-matter `---`) was invisible to its readers.
pub(crate) fn strip_bom(s: &str) -> &str {
    s.strip_prefix('\u{feff}').unwrap_or(s)
}

/// Removes up to `max` leading `>` quote markers (each with the space after
/// it) from `line`, then trims. Returns how many it removed.
fn unquote(line: &str, max: usize) -> (usize, &str) {
    let mut s = line.trim();
    let mut depth = 0;
    while depth < max {
        match s.strip_prefix('>') {
            Some(rest) => {
                s = rest.trim_start();
                depth += 1;
            }
            None => break,
        }
    }
    (depth, s)
}

impl Fence {
    /// The fence `raw` opens, or `None` if it opens none. Three or more
    /// backticks or tildes, behind any number of quote markers. A backtick
    /// fence's info string may not contain a backtick (CommonMark), so
    /// `` ```code``` `` written on one line is inline code and opens nothing.
    /// `chronos` is true when the info string's *first word* is exactly
    /// `chronos`, so ` ```chronos title=x ` is a Chronos block and
    /// `Chronos` is not (see the module doc for what was and was not checked).
    pub(crate) fn open(raw: &str) -> Option<Fence> {
        let (depth, body) = unquote(raw, usize::MAX);
        let ch = *body.as_bytes().first()?;
        if ch != b'`' && ch != b'~' {
            return None;
        }
        let len = body.bytes().take_while(|&b| b == ch).count();
        let info = body[len..].trim();
        if len < 3 || (ch == b'`' && info.contains('`')) {
            return None;
        }
        Some(Fence { ch, len, depth, chronos: info.split_whitespace().next() == Some("chronos") })
    }

    /// What `raw` is inside this fence. A closer is a run of the opener's own
    /// character, at least as long, and nothing else on the line.
    pub(crate) fn step<'a>(&self, raw: &'a str) -> Step<'a> {
        let (depth, body) = unquote(raw, self.depth);
        if depth < self.depth {
            return Step::Left;
        }
        if body.len() >= self.len && body.bytes().all(|b| b == self.ch) {
            return Step::Close;
        }
        Step::Content(body)
    }

    /// Whether the fence was opened inside a block quote.
    pub(crate) fn quoted(&self) -> bool {
        self.depth > 0
    }
}

/// Reads one trimmed body line of a chronos block into `out`: a blank line,
/// a `>` view flag or a `#` comment is valid and not an event; an item line
/// is an event; anything else is listed in `skipped`, never dropped. Shared
/// by [`parse`] and `timelines::detect_forms` so the two cannot disagree
/// about a line.
pub(crate) fn read_body_line(out: &mut Chronos, line: &str) {
    if line.is_empty() || line.starts_with('>') || line.starts_with('#') {
        // blank, a view flag, or a comment: valid, and not an event
    } else if let Some(ev) = parse_line(line) {
        out.events.push(ev);
    } else {
        out.skipped.push(line.to_string());
    }
}

/// Every ` ```chronos ` block in `text`: the shapes Obsidian draws as one.
///
/// * **Fences** are CommonMark's ([`Fence`]): three or more backticks or
///   tildes, a closer of the same character at least as long, so a longer
///   outer fence holds a shorter inner one. The Chronos plugin registers a
///   code-block processor for `chronos` (`registerMarkdownCodeBlockProcessor`,
///   `clairefro/obsidian-plugin-chronos` `main.ts`, read 2026-12-20) and does
///   no fence parsing of its own, so whatever Obsidian reads as a code block
///   whose language is `chronos` is drawn, tildes and callouts included.
/// * **An unclosed fence runs to the end of the document** (to the end of its
///   quote, when it opened inside one), as CommonMark -- and so Obsidian --
///   reads one. Both readers of this crate do the same (the reader in
///   `timelines::detect_forms` used to emit a block only at its closer).
/// * **Other fences are tracked too**, so a ` ```chronos ` line inside a
///   ` ````md ` example is the example's text, not a block.
/// * A leading BOM is ignored ([`strip_bom`]).
/// * **Not read, on purpose:** `Chronos` (capitalised) and any first word but
///   exactly `chronos`. Whether Obsidian matches a processor's language
///   case-insensitively was not established from any source that could be
///   read, so the plugin's own spelling is the only one accepted.
pub fn parse(text: &str) -> Chronos {
    let mut out = Chronos::default();
    let mut inside: Option<Fence> = None;
    for raw in strip_bom(text).lines() {
        if let Some(f) = inside {
            match f.step(raw) {
                Step::Content(line) => {
                    if f.chronos {
                        read_body_line(&mut out, line);
                    }
                    continue;
                }
                Step::Close => {
                    inside = None;
                    continue;
                }
                Step::Left => inside = None,
            }
        }
        if let Some(f) = Fence::open(raw) {
            out.blocks += f.chronos as usize;
            inside = Some(f);
        }
    }
    out
}

/// One fenced block of a note, as the note editor needs it to draw the note (`markdown_editor.gd`
/// `_to_bbcode`, through `vault_note_fences`). Line numbers are 0-based, in `text.lines()` order (a leading BOM
/// removed), which is the editor's own `split("\n")` order once its `\r\n` are folded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FenceSpan {
    /// The line holding the opener.
    pub open: usize,
    /// The last line the block covers: its closer, or, when it never closed, its last content line (or the opener).
    /// The line after it is an ordinary line to read again.
    pub close: usize,
    /// Whether a closer line was found. `false` is "ran to the end of the note, or of its quote".
    pub closed: bool,
    /// Whether the info string's first word is exactly `chronos` (the same test as [`parse`]).
    pub chronos: bool,
    /// Whether the block opened behind `>` quote markers (a callout).
    pub quoted: bool,
    /// The content lines joined with `\n`. A quoted block's have their markers removed and are trimmed; a plain
    /// block's are as written, so a code block keeps its indentation.
    pub body: String,
}

/// Every fenced block of `text`, chronos or not, by the SAME [`Fence`] rule [`parse`] reads with: the note editor
/// draws the note from this list instead of keeping a fence rule of its own (the editor toggled on any line
/// starting with three backticks, so it disagreed with the scan on tildes, a longer fence, an info string, a
/// callout, a BOM and a block inside an example; verifier 2026-12-20). It never judges a block's content.
/// Pinned against `parse` by `fence_spans_agree_with_parse_on_every_shape`.
pub fn fences(text: &str) -> Vec<FenceSpan> {
    let mut out = Vec::new();
    // The open block, the line it opened on, the last line it has covered, and its content lines.
    let mut inside: Option<(Fence, usize, usize, Vec<&str>)> = None;
    let finish = |out: &mut Vec<FenceSpan>, (f, open, last, body): (Fence, usize, usize, Vec<&str>), closed: bool| {
        out.push(FenceSpan { open, close: last, closed, chronos: f.chronos, quoted: f.quoted(), body: body.join("\n") });
    };
    for (i, raw) in strip_bom(text).lines().enumerate() {
        if let Some((f, open, last, mut body)) = inside.take() {
            match f.step(raw) {
                Step::Content(line) => {
                    body.push(if f.quoted() { line } else { raw });
                    inside = Some((f, open, i, body));
                    continue;
                }
                Step::Close => {
                    finish(&mut out, (f, open, i, body), true);
                    continue;
                }
                Step::Left => finish(&mut out, (f, open, last, body), false),
            }
        }
        if let Some(f) = Fence::open(raw) {
            inside = Some((f, i, i, Vec::new()));
        }
    }
    if let Some(b) = inside {
        finish(&mut out, b, false);
    }
    out
}

/// One trimmed item line, or `None` if it is not one.
pub fn parse_line(line: &str) -> Option<Event> {
    let mut chars = line.chars();
    let kind = match chars.next()? {
        '-' => Kind::Event,
        '@' => Kind::Period,
        '*' => Kind::Point,
        '=' => Kind::Marker,
        _ => return None,
    };
    let rest = chars.as_str().trim_start().strip_prefix('[')?;
    let close = rest.find(']')?;
    let ((start, start_md), (end, end_md)) = match rest[..close].split_once('~') {
        Some((a, b)) => {
            let (y, md) = date(b)?;
            (date(a)?, (Some(y), md))
        }
        None => (date(&rest[..close])?, (None, None)),
    };
    let mut rest = rest[close + 1..].trim_start();

    let mut color = None;
    if let Some(r) = rest.strip_prefix('#') {
        let n = r.find(char::is_whitespace).unwrap_or(r.len());
        color = Some(r[..n].to_string()).filter(|c| !c.is_empty());
        rest = r[n..].trim_start();
    }
    let mut group = None;
    if let Some(r) = rest.strip_prefix('{') {
        let n = r.find('}')?;
        group = Some(r[..n].trim().to_string()).filter(|g| !g.is_empty());
        rest = r[n + 1..].trim_start();
    }
    let (name, description) = match rest.split_once('|') {
        Some((n, d)) => (n.trim(), Some(d.trim().to_string()).filter(|d| !d.is_empty())),
        None => (rest.trim(), None),
    };
    if name.is_empty() {
        return None;
    }
    Some(Event { kind, start, end, start_md, end_md, color, group, name: name.to_string(), description })
}

/// The signed year out of a Chronos date, plus its month/day when they are
/// well-formed and exist in [`MONTH_DAYS`]. The part after the year must be
/// empty or begin `-…` / `T…`, so `[12x]` is refused rather than read as 12;
/// what follows a `-` is kept if it can be and otherwise ignored, which is
/// how every such date was read before month/day were kept at all.
fn date(s: &str) -> Option<(i64, Option<MonthDay>)> {
    let s = s.trim();
    let (neg, body) = match s.strip_prefix('-') {
        Some(b) => (true, b),
        None => (false, s),
    };
    let digits = body.len() - body.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    if digits == 0 {
        return None;
    }
    let tail = &body[digits..];
    if !(tail.is_empty() || tail.starts_with('-') || tail.starts_with('T')) {
        return None;
    }
    let y: i64 = body[..digits].parse().ok()?;
    Some((if neg { -y } else { y }, month_day(tail)))
}

/// `-MM` or `-MM-DD`, either optionally followed by `T…`; `None` for
/// anything else, including a month or day [`MonthDay::new`] refuses.
fn month_day(tail: &str) -> Option<MonthDay> {
    let rest = tail.strip_prefix('-')?;
    let rest = rest.split_once('T').map_or(rest, |(d, _)| d);
    let two = |p: &str| if p.len() == 2 && p.bytes().all(|b| b.is_ascii_digit()) { p.parse::<u8>().ok() } else { None };
    match rest.split_once('-') {
        None => MonthDay::new(two(rest)?, None),
        Some((m, d)) => MonthDay::new(two(m)?, Some(two(d)?)),
    }
}

/// The one Chronos line for `e`, such that `parse_line(&to_line(e)?) ==
/// Some(e.clone())`:
///
/// ```text
/// - [start~end] #color {group} name | description
/// ```
///
/// with each optional part left out when absent. `Err` names the field that
/// cannot be written so it reads back the same — padding or a line break
/// anywhere, an empty optional (write `None`), a name starting `#` or `{` (the
/// reader would take it for a colour or a group; refused even when a colour or
/// group precedes it and it would survive — one rule an author can read beats
/// three) or holding `|` (the reader
/// would split a description off it), a colour holding whitespace, a group
/// holding `}`, or an end year before the start.
pub fn to_line(e: &Event) -> Result<String, String> {
    /// Refuses an empty `s`, or one with leading/trailing whitespace or an
    /// embedded line break, for the field named `what` -- shared by every
    /// field [`to_line`] validates so the message is consistent.
    fn clean<'a>(what: &str, s: &'a str) -> Result<&'a str, String> {
        if s.trim().is_empty() {
            return Err(format!("the {what} is empty"));
        }
        if s.trim() != s || s.contains(['\n', '\r']) {
            return Err(format!("the {what} has leading/trailing spaces or a line break"));
        }
        Ok(s)
    }
    let name = clean("name", &e.name).map_err(|_| "an event needs a name, on one line".to_string())?;
    if name.starts_with(['#', '{']) || name.contains('|') {
        return Err("the name cannot start with # or {, or contain |".into());
    }
    let sym = match e.kind {
        Kind::Event => '-',
        Kind::Period => '@',
        Kind::Point => '*',
        Kind::Marker => '=',
    };
    // A month/day is written only as a value the reader keeps: one that
    // exists in `MONTH_DAYS`, and never on an end that is not there.
    let valid = |md: Option<MonthDay>| md.is_none_or(|m| MonthDay::new(m.month, m.day) == Some(m));
    if !valid(e.start_md) || !valid(e.end_md) {
        return Err(format!("a month/day must exist in the {DAYS_PER_YEAR}-day calendar"));
    }
    let mut out = format!("{sym} [{}", format_date(e.start, e.start_md));
    if let Some(end) = e.end {
        if end < e.start {
            return Err(format!("the end year {end} is before the start year {}", e.start));
        }
        if let (true, Some(a), Some(b)) = (end == e.start, e.start_md, e.end_md)
            && b.day_of_year() < a.day_of_year()
        {
            return Err(format!(
                "the end date {} is before the start date {}",
                format_date(end, e.end_md),
                format_date(e.start, e.start_md)
            ));
        }
        out += &format!("~{}", format_date(end, e.end_md));
    } else if e.end_md.is_some() {
        return Err("an end month/day needs an end year".into());
    }
    out.push(']');
    if let Some(c) = &e.color {
        let c = clean("colour", c)?;
        if c.contains(char::is_whitespace) {
            return Err("the colour must be one word, e.g. red or ff8800".into());
        }
        out += &format!(" #{c}");
    }
    if let Some(g) = &e.group {
        let g = clean("group", g)?;
        if g.contains('}') {
            return Err("the group cannot contain }".into());
        }
        out += &format!(" {{{g}}}");
    }
    out += &format!(" {name}");
    if let Some(d) = &e.description {
        out += &format!(" | {}", clean("description", d)?);
    }
    Ok(out)
}

/// `text` with `line` added as the last line of its last ` ```chronos `
/// block, or — when it has none — with a new block holding `line` appended
/// at the end of the note. Every other byte is kept.
///
/// A block inside Cartalith's machine block (`block.rs`) is **never** the
/// target, because that block is replaced wholesale on the next Cartalith
/// write (`STORY_PLANNING_SCOPE.md` §3) and the event would be lost; a note
/// whose machine block cannot be delimited is refused the same way
/// [`crate::block::upsert`] refuses it. The fence is recognised exactly as
/// [`parse`] recognises it (the same [`Fence`]), so the line lands where the reader looks. A block inside a
/// quote is never the target: a new block is appended after it instead.
pub fn append_line(text: &str, line: &str) -> Result<String, crate::block::BlockError> {
    let machine: Vec<std::ops::Range<usize>> =
        crate::block::blocks(text)?.into_iter().map(|b| b.span).collect();
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    // (offset of the closing fence line, or None when unclosed) of the last
    // usable block; outer None = no usable block.
    let mut target: Option<Option<usize>> = None;
    let mut open: Option<(Fence, bool)> = None; // (fence, usable)
    let mut at = 0usize;
    for (n, raw) in text.split_inclusive('\n').enumerate() {
        let l = if n == 0 { strip_bom(raw) } else { raw };
        let mut line_done = false;
        if let Some((f, usable)) = open {
            match f.step(l) {
                Step::Content(_) => line_done = true,
                Step::Close => {
                    if usable {
                        target = Some(Some(at));
                    }
                    open = None;
                    line_done = true;
                }
                Step::Left => open = None,
            }
        }
        if !line_done {
            if let Some(f) = Fence::open(l) {
                // A block inside a quote is read but never written to: the
                // line would need the quote's `>` prefix, and a plain block
                // appended after the quote is read just the same.
                let usable = f.chronos && !f.quoted() && !machine.iter().any(|m| m.contains(&at));
                if usable {
                    target = Some(None);
                }
                open = Some((f, usable));
            }
        }
        at += raw.len();
    }
    // An unclosed usable block that is the LAST block runs to the end of the
    // note, so appending at the end lands inside it — as the reader sees it.
    let sep = |t: &str| if t.is_empty() || t.ends_with('\n') { "" } else { nl };
    Ok(match target {
        Some(Some(close)) => format!("{}{line}{nl}{}", &text[..close], &text[close..]),
        Some(None) => format!("{text}{}{line}{nl}", sep(text)),
        None => {
            let gap = if text.is_empty() || text.ends_with("\n\n") || text.ends_with("\r\n\r\n") {
                String::new()
            } else {
                format!("{}{nl}", sep(text))
            };
            format!("{text}{gap}```chronos{nl}{line}{nl}```{nl}")
        }
    })
}

/// Unit tests for the Chronos reader ([`parse`]/[`parse_line`]), the writer
/// ([`to_line`]/[`append_line`]) and the [`MonthDay`] calendar.
#[cfg(test)]
mod tests {
    use super::*;

    /// Wraps `body` in a ` ```chronos ` block, with real prose on both sides
    /// -- every fixture built from this proves the reader finds the block
    /// inside a real note, not just at the top of a bare string.
    fn block(body: &str) -> String {
        format!("# Nareth\n\nProse the author wrote.\n\n```chronos\n{body}\n```\n\nMore prose.\n")
    }

    /// Protects: the owner's own example lines for every optional part
    /// (date-only, range, description, colour, group, non-ASCII name)
    /// read exactly, in order, with no line skipped.
    #[test]
    fn the_owner_supplied_examples_read_exactly() {
        let c = parse(&block(
            "- [1879-03-14] Einstein born\n\
             - [1991~2001] Time I believed in Santa\n\
             - [1991~2001] Time I believed in Santa | ended when my brother tried to videotape Santa with a hidden camera\n\
             - [2001~2009] #red Bush\n\
             - [1916] {Marina Tsvetaeva} \"Подруга\"",
        ));
        assert_eq!(c.blocks, 1);
        assert!(c.skipped.is_empty(), "{:?}", c.skipped);
        assert_eq!(c.events.len(), 5);
        let e = &c.events[0];
        assert_eq!((e.kind, e.start, e.end, e.name.as_str()), (Kind::Event, 1879, None, "Einstein born"));
        assert_eq!((c.events[1].start, c.events[1].end), (1991, Some(2001)));
        assert_eq!(c.events[1].description, None);
        assert_eq!(
            c.events[2].description.as_deref(),
            Some("ended when my brother tried to videotape Santa with a hidden camera")
        );
        assert_eq!(c.events[2].name, "Time I believed in Santa");
        assert_eq!(c.events[3].color.as_deref(), Some("red"));
        assert_eq!(c.events[3].name, "Bush");
        assert_eq!(c.events[4].group.as_deref(), Some("Marina Tsvetaeva"));
        assert_eq!(c.events[4].name, "\"Подруга\"");
        assert_eq!(c.events[4].start, 1916);
    }

    /// Protects: a negative-year range reads correctly, all four
    /// optional parts read together on one line, and a `T…` time
    /// suffix is accepted and dropped.
    #[test]
    fn negative_years_and_a_full_colour_group_description_line() {
        let c = parse(&block("- [-300~250] #ff8800 {Wars} The long siege | walls held"));
        let e = &c.events[0];
        assert_eq!((e.start, e.end), (-300, Some(250)));
        assert_eq!(e.color.as_deref(), Some("ff8800"));
        assert_eq!(e.group.as_deref(), Some("Wars"));
        assert_eq!(e.name, "The long siege");
        assert_eq!(e.description.as_deref(), Some("walls held"));
        assert_eq!(parse_line("- [-1200-06-01T12:00:00] Flood").unwrap().start, -1200);
    }

    /// Protects: all four leading symbols (`-`, `@`, `*`, `=`) read as
    /// their own `Kind`, sharing the one grammar for the rest of the line.
    #[test]
    fn periods_points_and_markers_share_the_grammar() {
        let c = parse(&block(
            "@ [1100~1250] #blue {Rule} Ashfall regency\n* [1180] Charter granted | by the regent\n= [1200] Census",
        ));
        let kinds: Vec<Kind> = c.events.iter().map(|e| e.kind).collect();
        assert_eq!(kinds, vec![Kind::Period, Kind::Point, Kind::Marker]);
        assert_eq!(c.events[0].end, Some(1250));
        assert_eq!(c.events[1].description.as_deref(), Some("by the regent"));
        assert_eq!(c.events[2].name, "Census");
    }

    /// Protects: a malformed item line does not abort the block -- every
    /// valid line before and after it still parses, and every rejected
    /// line (and unrelated prose) is reported verbatim in `skipped`.
    #[test]
    fn a_malformed_line_is_skipped_and_reported_not_fatal() {
        let c = parse(&block(
            "- [1200] Good one\n- 1201 no brackets\n- [12x] bad year\n- [1203]\n- [1204 unclosed\nplain prose\n- [1205] Also good",
        ));
        let names: Vec<&str> = c.events.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["Good one", "Also good"]);
        assert_eq!(
            c.skipped,
            vec!["- 1201 no brackets", "- [12x] bad year", "- [1203]", "- [1204 unclosed", "plain prose"]
        );
    }

    /// Protects: `> ` view flags, `#` comments and blank lines inside a
    /// block are passed over silently -- neither read as events nor
    /// reported as skipped.
    #[test]
    fn flags_comments_and_blank_lines_are_neither_events_nor_errors() {
        let c = parse(&block("> ORDERBY start\n> DEFAULTVIEW -100|300\n\n# a comment\n- [7] Seven"));
        assert_eq!(c.events.len(), 1);
        assert!(c.skipped.is_empty(), "{:?}", c.skipped);
    }

    /// Protects: an item line outside any fence is not read at all, a
    /// plain or differently-languaged fence is not a chronos block, and
    /// an empty chronos block still counts (`blocks: 1`, `events: 0`) so
    /// "no block" and "an empty block" stay distinguishable.
    #[test]
    fn no_block_an_empty_block_and_other_fences() {
        assert_eq!(parse("# Nareth\n\n- [1200] Not in a block\n"), Chronos::default());
        assert_eq!(parse("```\n- [1200] plain fence\n```\n```rust\n- [1] x\n```\n").events.len(), 0);
        let empty = parse("```chronos\n```\n");
        assert_eq!((empty.blocks, empty.events.len()), (1, 0));
    }

    /// Protects: two separate chronos blocks in one document are both
    /// read (in order), a longer fence (` ```` `) is honoured as its own
    /// open/close pair, and an item line between the blocks is not read.
    #[test]
    fn two_blocks_are_both_read_and_text_after_a_block_is_not() {
        let t = "```chronos\n- [1] A\n```\n- [2] outside\n````chronos\n- [3] B\n````\n";
        let c = parse(t);
        assert_eq!(c.blocks, 2);
        let names: Vec<&str> = c.events.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["A", "B"]);
    }

    /// Protects: an unclosed ` ```chronos ` fence reads as CommonMark
    /// reads it -- to the end of the document, not zero events.
    #[test]
    fn an_unclosed_fence_runs_to_the_end_of_the_note() {
        let c = parse("```chronos\n- [1] A\n- [2] B");
        assert_eq!(c.events.len(), 2);
    }

    /// Builds an [`Event`] with every optional part set explicitly, for the
    /// write-path tests below.
    fn ev(start: i64, end: Option<i64>, color: Option<&str>, group: Option<&str>, name: &str, desc: Option<&str>) -> Event {
        Event {
            kind: Kind::Event,
            start,
            end,
            start_md: None,
            end_md: None,
            color: color.map(str::to_string),
            group: group.map(str::to_string),
            name: name.to_string(),
            description: desc.map(str::to_string),
        }
    }

    /// The write path's correctness bar: every combination of the four
    /// optional parts (2^4 = 16), each written by `to_line` and read back by
    /// the unmodified `parse_line` — and the literal text for the owner's own
    /// cheatsheet forms, so a serializer that round-tripped through some
    /// private dialect would still fail.
    ///
    /// Protects: `to_line`/`parse_line` round-trip for all 16 optional-part
    /// combinations and for five of the owner's own example lines, matching
    /// the real reader rather than a private dialect.
    #[test]
    fn every_optional_combination_round_trips_through_the_real_parser() {
        for mask in 0..16u8 {
            let e = ev(
                -250,
                (mask & 1 != 0).then_some(250),
                (mask & 2 != 0).then_some("ff8800"),
                (mask & 4 != 0).then_some("Marina Tsvetaeva"),
                "\"Подруга\" #2 ~ [x]",
                (mask & 8 != 0).then_some("walls held | twice"),
            );
            let line = to_line(&e).unwrap();
            assert_eq!(parse_line(&line), Some(e), "mask {mask}: {line}");
        }
        assert_eq!(to_line(&ev(1879, None, None, None, "Einstein born", None)).unwrap(), "- [1879] Einstein born");
        assert_eq!(to_line(&ev(2001, Some(2009), Some("red"), None, "Bush", None)).unwrap(), "- [2001~2009] #red Bush");
        assert_eq!(
            to_line(&ev(1991, Some(2001), None, None, "Time I believed in Santa", Some("ended when my brother tried to videotape Santa with a hidden camera"))).unwrap(),
            "- [1991~2001] Time I believed in Santa | ended when my brother tried to videotape Santa with a hidden camera"
        );
        assert_eq!(to_line(&ev(1916, None, None, Some("Marina Tsvetaeva"), "\"Подруга\"", None)).unwrap(), "- [1916] {Marina Tsvetaeva} \"Подруга\"");
        assert_eq!(
            to_line(&ev(-300, Some(250), Some("ff8800"), Some("Wars"), "The long siege", Some("walls held"))).unwrap(),
            "- [-300~250] #ff8800 {Wars} The long siege | walls held"
        );
    }

    /// Protects: `to_line` writes each non-Event kind's own leading
    /// symbol, and each round-trips through `parse_line`.
    #[test]
    fn the_other_three_kinds_write_their_own_symbol() {
        for (kind, sym) in [(Kind::Period, '@'), (Kind::Point, '*'), (Kind::Marker, '=')] {
            let e = Event { kind, ..ev(1200, None, None, None, "Census", None) };
            let line = to_line(&e).unwrap();
            assert_eq!(line, format!("{sym} [1200] Census"));
            assert_eq!(parse_line(&line), Some(e));
        }
    }

    /// Every value `to_line` refuses is one the reader would NOT give back
    /// as written — checked against the reader, not just asserted.
    ///
    /// Protects: every listed write-refusal case, that a refused name really
    /// does misread when forced through anyway, and that a same-year range
    /// (not "before") is written and refused correctly.
    #[test]
    fn values_that_would_not_read_back_are_refused() {
        let bad = [
            ev(1, None, None, None, "", None),
            ev(1, None, None, None, " padded", None),
            ev(1, None, None, None, "two\nlines", None),
            ev(1, None, None, None, "#hashtag", None),
            ev(1, None, None, None, "{braced}", None),
            ev(1, None, None, None, "a | b", None),
            ev(1, None, Some(""), None, "x", None),
            ev(1, None, Some("dark red"), None, "x", None),
            ev(1, None, None, Some("a}b"), "x", None),
            ev(1, None, None, Some(""), "x", None),
            ev(1, None, None, None, "x", Some("")),
            ev(1, None, None, None, "x", Some("a\nb")),
            ev(5, Some(4), None, None, "x", None),
        ];
        for e in bad {
            assert!(to_line(&e).is_err(), "should refuse {e:?}");
        }
        // Each refused name really does misread without the refusal.
        assert_eq!(parse_line("- [1] #hashtag").map(|e| e.name), None);
        assert_eq!(parse_line("- [1] a | b").unwrap().name, "a");
        // A same-year range is not "before", and is written.
        let same = ev(5, Some(5), None, None, "x", None);
        assert_eq!(parse_line(&to_line(&same).unwrap()), Some(same));
    }

    // ---------- the calendar (SP-2, Ruling AO) ----------

    /// The table itself, as literals -- not asserted against its own sum.
    ///
    /// Protects: [`MONTH_DAYS`]'s literal values and [`DAYS_PER_YEAR`], and
    /// that [`MonthDay::new`] refuses Feb 29, Apr 31, month 0 and month 13
    /// while accepting a bare month as its 1st day.
    #[test]
    fn the_calendar_is_the_gregorian_lengths_with_no_leap_day() {
        assert_eq!(MONTH_DAYS, [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]);
        assert_eq!(MONTH_DAYS.iter().map(|&d| i64::from(d)).sum::<i64>(), 365);
        assert_eq!(DAYS_PER_YEAR, 365);
        assert_eq!(MonthDay::new(2, Some(28)).map(MonthDay::day_of_year), Some(58));
        assert_eq!(MonthDay::new(2, Some(29)), None, "no leap day, in any year");
        assert_eq!(MonthDay::new(4, Some(31)), None);
        assert_eq!(MonthDay::new(0, None), None);
        assert_eq!(MonthDay::new(13, None), None);
        assert_eq!(MonthDay::new(12, Some(31)).map(MonthDay::day_of_year), Some(364));
        assert_eq!(MonthDay::new(3, None).map(MonthDay::day_of_year), Some(59), "a bare month is its 1st");
    }

    /// Protects: `MonthDay::day_of_year`/`from_day_of_year` round-trip
    /// for every day of the 365-day year, consecutive days are actually
    /// consecutive dates, and an out-of-range day returns `None`.
    #[test]
    fn every_day_of_the_year_round_trips_through_month_and_day() {
        let mut prev: Option<MonthDay> = None;
        for doy in 0..365 {
            let md = MonthDay::from_day_of_year(doy).unwrap();
            assert_eq!(md.day_of_year(), doy);
            assert_eq!(MonthDay::new(md.month, md.day), Some(md), "day {doy} is a real date");
            if let Some(p) = prev {
                // Consecutive: the next day in the month, or the 1st of the next.
                let next_in_month = md.month == p.month && md.day == p.day.map(|d| d + 1);
                let next_month = md.month == p.month + 1 && md.day == Some(1);
                assert!(next_in_month || next_month, "{p:?} -> {md:?}");
            }
            prev = Some(md);
        }
        assert_eq!(MonthDay::from_day_of_year(-1), None);
        assert_eq!(MonthDay::from_day_of_year(365), None);
    }

    /// Protects: `day_number`/`date_of_day_number` round-trip across a
    /// wide range including negative years, count consistently across
    /// the year-0 boundary, and a year-only date is treated as 1 January.
    #[test]
    fn day_numbers_count_across_years_and_across_zero() {
        let d = |y, m, dd| day_number(y, MonthDay::new(m, Some(dd)));
        assert_eq!(d(0, 1, 1), 0);
        assert_eq!(d(1, 1, 1), 365);
        assert_eq!(d(-1, 12, 31), -1, "the day before year 0");
        assert_eq!(d(1879, 3, 14) - d(1879, 1, 1), 72);
        assert_eq!(d(1880, 1, 1) - d(1879, 12, 31), 1);
        for n in [-800_000, -366, -365, -1, 0, 1, 364, 365, 686_000] {
            let (y, md) = date_of_day_number(n);
            assert_eq!(day_number(y, Some(md)), n);
        }
        assert_eq!(date_of_day_number(-1), (-1, MonthDay { month: 12, day: Some(31) }));
        assert_eq!(day_number(1200, None), 1200 * 365, "a year-only date is 1 January");
    }

    /// Protects: a full date, a range with mixed month/day granularity,
    /// a real owner-vault `YYYY-MM` line, and a year-only date each keep
    /// exactly the month/day precision written; a date this calendar has
    /// no room for (Feb 29, month 13, etc.) still parses as its bare
    /// year rather than being refused (Ruling AO's loose acceptance).
    #[test]
    fn month_and_day_are_kept_when_written_and_absent_when_not() {
        let e = parse_line("- [1879-03-14] Einstein born").unwrap();
        assert_eq!((e.start, e.start_md), (1879, MonthDay::new(3, Some(14))));
        let e = parse_line("- [-1200-06-01T12:00:00~-1199-02] Flood").unwrap();
        assert_eq!((e.start, e.start_md), (-1200, MonthDay::new(6, Some(1))));
        assert_eq!((e.end, e.end_md), (Some(-1199), MonthDay::new(2, None)));
        // The owner's own vault line: a year and a month.
        let e = parse_line("- [4349-09] #808080 Rot – Kaen | Nine months post-Fall.").unwrap();
        assert_eq!((e.start, e.start_md), (4349, MonthDay::new(9, None)));
        // Year-only: absent, exactly as before.
        let e = parse_line("- [1991~2001] Santa").unwrap();
        assert_eq!((e.start_md, e.end_md), (None, None));
        // A date this calendar has no room for still reads as its year --
        // the reader's loose acceptance is unchanged, only the month is not kept.
        for bad in ["- [2000-02-29] Leap", "- [2000-13] X", "- [2000-1-5] X", "- [2000-00-10] X", "- [2000-04-31] X"] {
            let e = parse_line(bad).unwrap_or_else(|| panic!("{bad} must still parse"));
            assert_eq!((e.start, e.start_md), (2000, None), "{bad}");
        }
    }

    /// Protects: `to_line`/`parse_line` round-trip a dated event
    /// including mixed month/day-vs-month-only ends and a negative year
    /// with a day, and refuse an invalid month/day, an end date before
    /// the start within one year, and an end month with no end year --
    /// while a same-day range is accepted, not treated as "before".
    #[test]
    fn a_dated_event_round_trips_and_an_undated_one_is_written_as_before() {
        let md = |m, d| MonthDay::new(m, d);
        let e = Event { start_md: md(3, Some(14)), end: Some(1880), end_md: md(2, None), ..ev(1879, None, Some("red"), None, "Stay", None) };
        let line = to_line(&e).unwrap();
        assert_eq!(line, "- [1879-03-14~1880-02] #red Stay");
        assert_eq!(parse_line(&line), Some(e));
        let neg = Event { start_md: md(12, Some(31)), ..ev(-7, None, None, None, "Eve", None) };
        assert_eq!(to_line(&neg).unwrap(), "- [-7-12-31] Eve");
        assert_eq!(parse_line(&to_line(&neg).unwrap()), Some(neg));
        // Refused: a date the reader would not give back, an end before the
        // start within one year, and an end month with no end year.
        assert!(to_line(&Event { start_md: Some(MonthDay { month: 2, day: Some(29) }), ..ev(1, None, None, None, "x", None) }).is_err());
        assert!(to_line(&Event { start_md: md(5, Some(2)), end_md: md(5, Some(1)), ..ev(1, Some(1), None, None, "x", None) }).is_err());
        assert!(to_line(&Event { end_md: md(5, None), ..ev(1, None, None, None, "x", None) }).is_err());
        // Same day both ends is not "before".
        let same = Event { start_md: md(5, Some(1)), end_md: md(5, Some(1)), ..ev(1, Some(1), None, None, "x", None) };
        assert_eq!(parse_line(&to_line(&same).unwrap()), Some(same));
    }

    /// Protects: `append_line` creates a new chronos block at the
    /// document's end when none exists, correctly for a trailing
    /// newline, no trailing newline, and a wholly empty document; and
    /// the appended line reads back through `parse`.
    #[test]
    fn a_note_without_a_block_gets_one_at_the_end() {
        let t = "# Nareth\n\nProse.\n";
        let out = append_line(t, "- [1] A").unwrap();
        assert_eq!(out, "# Nareth\n\nProse.\n\n```chronos\n- [1] A\n```\n");
        let no_nl = append_line("# Nareth", "- [1] A").unwrap();
        assert_eq!(no_nl, "# Nareth\n\n```chronos\n- [1] A\n```\n");
        assert_eq!(append_line("", "- [1] A").unwrap(), "```chronos\n- [1] A\n```\n");
        assert_eq!(parse(&out).events[0].name, "A");
    }

    /// Protects: `append_line` appends inside an existing block in
    /// source order (never sorted in), targets the LAST of several
    /// blocks, honours a longer fence, handles an unclosed trailing
    /// block, and preserves CRLF line endings.
    #[test]
    fn a_line_is_appended_inside_the_last_existing_block() {
        let t = block("- [2] B\n- [1] A");
        let out = append_line(&t, "- [3] C").unwrap();
        assert_eq!(out, t.replace("- [1] A\n```", "- [1] A\n- [3] C\n```"));
        let c = parse(&out);
        assert_eq!((c.blocks, c.events.len()), (1, 3));
        assert_eq!(c.events[2].name, "C", "appended in source order, not sorted");
        // Two blocks: the last one gets it. Longer fences are honoured.
        let two = "```chronos\n- [1] A\n```\n````chronos\n- [2] B\n````\ntail\n";
        assert_eq!(append_line(two, "- [3] C").unwrap(), "```chronos\n- [1] A\n```\n````chronos\n- [2] B\n- [3] C\n````\ntail\n");
        // Unclosed: runs to the end, so the line goes at the end.
        assert_eq!(append_line("```chronos\n- [1] A", "- [2] B").unwrap(), "```chronos\n- [1] A\n- [2] B\n");
        // CRLF notes stay CRLF.
        assert_eq!(append_line("```chronos\r\n- [1] A\r\n```\r\n", "- [2] B").unwrap(), "```chronos\r\n- [1] A\r\n- [2] B\r\n```\r\n");
    }

    /// Protects: `append_line` never targets a chronos block that lives
    /// inside Cartalith's own machine block (which is replaced wholesale
    /// on the next write) -- it appends a fresh block after it instead --
    /// and refuses outright when the machine block itself cannot be
    /// delimited.
    #[test]
    fn a_block_inside_the_machine_block_is_never_the_target() {
        use crate::block::{BEGIN_PREFIX, END_MARKER};
        let t = format!("# N\n\n{BEGIN_PREFIX} entity=\"settlement:1\" version=\"1\" -->\n```chronos\n- [1] Machine\n```\n{END_MARKER}\n\nProse.\n");
        let out = append_line(&t, "- [2] Mine").unwrap();
        assert!(out.starts_with(&t), "the machine block is untouched");
        assert!(out.ends_with("Prose.\n\n```chronos\n- [2] Mine\n```\n"), "{out}");
        // An unterminated machine block is refused, not guessed around.
        assert!(append_line(&format!("{BEGIN_PREFIX} -->\n```chronos\n```\n"), "- [2] Mine").is_err());
    }

    /// The owner's real block shape, synthetic (the vault was not opened): a plain three-backtick fence at
    /// column 0, LF, 16 `-` events (one dated `YYYY-MM`), 4 `@` periods, 1 `=` marker, 2 `>` flags -- 21 items.
    fn owner_shaped_note() -> String {
        let mut b = String::from("> DEFAULTVIEW: timeline\n> ORDERBY: time\n");
        for i in 0..16 {
            let date = if i == 3 { "3100-04".to_string() } else { format!("{}", 3000 + i * 50) };
            b += &format!("- [{date}] Event {i} | note\n");
        }
        for i in 0..4 {
            b += &format!("@ [{}~{}] Period {i}\n", 3000 + i * 300, 3200 + i * 300);
        }
        b += "= [3500] Marker\n";
        format!("# Timeline Summary\n\nProse.\n\n```chronos\n{b}```\n\nMore prose.\n")
    }

    /// Protects: the owner's real block shape still reads exactly 21 items with nothing skipped, in
    /// one block, after the fence reader was rewritten (the plain case must not move).
    #[test]
    fn the_owner_shaped_block_still_reads_21() {
        let c = parse(&owner_shaped_note());
        assert_eq!((c.blocks, c.events.len(), c.skipped.len()), (1, 21, 0));
    }

    /// Protects: a longer outer fence holds a shorter inner one (the verifier's `four_ticks.md`, which read
    /// 1 of 2 events through `detect_forms`): both events read, the inner ``` line is a listed skipped line,
    /// and the closer needs the opener's length (a ``` line does not end a ```` block).
    #[test]
    fn a_four_backtick_fence_holds_an_inner_three_backtick_line() {
        let c = parse("````chronos\n- [1] A\n```\n- [2] B\n````\n- [3] outside\n");
        let names: Vec<&str> = c.events.iter().map(|e| e.name.as_str()).collect();
        assert_eq!((c.blocks, names, c.skipped), (1, vec!["A", "B"], vec!["```".to_string()]));
    }

    /// Protects: tilde fences are Chronos blocks (Obsidian: "three or more backticks or three or more
    /// tildes"), a closer must be the opener's own character, so ``` is content in `~~~`, and ~~~ is
    /// content in a backtick fence.
    #[test]
    fn a_tilde_fence_is_read_and_only_its_own_character_closes_it() {
        let c = parse("~~~chronos\n- [1] A\n```\n- [2] B\n~~\n- [3] C\n~~~\n- [4] outside\n");
        let names: Vec<&str> = c.events.iter().map(|e| e.name.as_str()).collect();
        assert_eq!((c.blocks, names), (1, vec!["A", "B", "C"]));
        let c = parse("```chronos\n- [1] A\n~~~\n- [2] B\n```\n");
        assert_eq!(c.events.len(), 2);
    }

    /// Protects: a note that begins with a BOM and a fence on its first line is read (U+FEFF is not
    /// content and `trim` does not remove it).
    #[test]
    fn a_bom_before_a_first_line_fence_is_ignored() {
        assert_eq!(parse("\u{feff}```chronos\n- [1] A\n```\n").events.len(), 1);
    }

    /// Protects: the info string. The first word decides (` ```chronos title=x ` is a block); `Chronos`
    /// and `chronosx` are not; a backtick fence whose info string holds a backtick is inline code, not a
    /// fence.
    #[test]
    fn the_first_word_of_the_info_string_must_be_exactly_chronos() {
        assert_eq!(parse("```chronos title=x\n- [1] A\n```\n").events.len(), 1);
        assert_eq!(parse("```Chronos\n- [1] A\n```\n").blocks, 0);
        assert_eq!(parse("```chronosx\n- [1] A\n```\n").blocks, 0);
        assert_eq!(parse("```chronos x`y\n- [1] A\n").blocks, 0);
    }

    /// Protects: a block in a callout or quote is read, with the quote markers removed (so a flag written
    /// `> > ORDERBY` is a flag, not a skipped line), and it ends at the first line outside the quote even
    /// with no closer; text after it is not read.
    #[test]
    fn a_block_inside_a_callout_is_read_and_ends_with_the_quote() {
        let c = parse("> [!note] History\n> ```chronos\n> > ORDERBY: time\n> - [1] A\n> @ [2~3] B\n> ```\n- [9] out\n");
        assert_eq!((c.blocks, c.events.len(), c.skipped.len()), (1, 2, 0));
        let c = parse("> ```chronos\n> - [1] A\n\n- [2] not in the quote\n");
        assert_eq!((c.blocks, c.events.len()), (1, 1));
    }

    /// Protects: an unclosed fence runs to the end (also behind trailing prose), and every other fence is
    /// tracked: a ```chronos line inside a ````md example is the example's text, not a block.
    #[test]
    fn other_fences_swallow_a_chronos_line_and_an_unclosed_one_runs_on() {
        let c = parse("````md\n```chronos\n- [1] A\n```\n````\n");
        assert_eq!((c.blocks, c.events.len()), (0, 0));
        let c = parse("```chronos\n- [1] A\nnot an item\n- [2] B\n");
        assert_eq!((c.events.len(), c.skipped.len()), (2, 1));
    }

    /// Protects: `append_line` finds the same blocks as `parse`: it lands inside a tilde block, behind a
    /// BOM, and never inside a quoted block (a new plain block follows instead, which `parse` reads); a
    /// ```chronos line inside a ````md example is not a target.
    #[test]
    fn append_line_follows_the_same_fences() {
        assert_eq!(append_line("~~~chronos\n- [1] A\n~~~\n", "- [2] B").unwrap(), "~~~chronos\n- [1] A\n- [2] B\n~~~\n");
        assert_eq!(append_line("\u{feff}```chronos\n- [1] A\n```\n", "- [2] B").unwrap(), "\u{feff}```chronos\n- [1] A\n- [2] B\n```\n");
        let q = "> ```chronos\n> - [1] A\n> ```\n";
        let out = append_line(q, "- [2] B").unwrap();
        assert_eq!(out, format!("{q}\n```chronos\n- [2] B\n```\n"));
        assert_eq!(parse(&out).events.len(), 2);
        let md = "````md\n```chronos\n- [1] A\n```\n````\n";
        assert!(append_line(md, "- [2] B").unwrap().ends_with("````\n\n```chronos\n- [2] B\n```\n"));
    }

    /// Protects: `fences` is the same reader as `parse` -- on every shape the verifier named (tildes, a
    /// longer fence, an info string, `Chronos`, a callout, a BOM, an example, unclosed) its chronos spans
    /// number `parse`'s blocks and their bodies read to `parse`'s events -- and the spans' lines are right:
    /// open, close, closed, quoted, body.
    #[test]
    fn fence_spans_agree_with_parse_on_every_shape() {
        let shapes = [
            "```chronos\n- [1] A\n```\n",
            "~~~chronos\n- [1] A\n```\n- [2] B\n~~~\n",
            "````chronos\n- [1] A\n```\n- [2] B\n````\n- [3] out\n",
            "```chronos title=x\n- [1] A\n```\n",
            "```Chronos\n- [1] A\n```\n",
            "> [!note] H\n> ```chronos\n> > ORDERBY: time\n> - [1] A\n> ```\n- [9] out\n",
            "> ```chronos\n> - [1] A\n\n- [2] not in the quote\n```chronos\n- [3] C\n```\n",
            "\u{feff}```chronos\n- [1] A\n```\n",
            "````md\n```chronos\n- [1] A\n```\n````\n```chronos\n- [2] B\n```\n",
            "```chronos\n- [1] A\nnot an item\n- [2] B\n",
        ];
        for s in shapes {
            let want = parse(s);
            let spans = fences(s);
            let mut got = Chronos::default();
            for sp in spans.iter().filter(|sp| sp.chronos) {
                got.blocks += 1;
                for l in sp.body.lines() {
                    read_body_line(&mut got, l.trim());
                }
            }
            assert_eq!((got.blocks, got.events.len(), got.skipped), (want.blocks, want.events.len(), want.skipped), "{s:?}");
        }
        // Lines and flags, literal.
        let s = "x\n````md\n```chronos\n  - [1] A\n```\n````\ny\n~~~chronos\n- [2] B\n";
        let spans = fences(s);
        assert_eq!(spans.len(), 2);
        assert_eq!((spans[0].open, spans[0].close, spans[0].closed, spans[0].chronos), (1, 5, true, false));
        assert_eq!(spans[0].body, "```chronos\n  - [1] A\n```");
        assert_eq!((spans[1].open, spans[1].close, spans[1].closed, spans[1].chronos, spans[1].quoted), (7, 8, false, true, false));
        // A quoted block ends before the first line outside its quote, which opens again as an ordinary line.
        let s = "> ```chronos\n> - [1] A\n\n```\ncode\n```\n";
        let spans = fences(s);
        assert_eq!(spans.len(), 2);
        assert_eq!((spans[0].open, spans[0].close, spans[0].closed, spans[0].quoted, spans[0].body.as_str()), (0, 1, false, true, "- [1] A"));
        assert_eq!((spans[1].open, spans[1].close, spans[1].closed), (3, 5, true));
        assert!(fences("no fences here\n").is_empty());
    }
}
