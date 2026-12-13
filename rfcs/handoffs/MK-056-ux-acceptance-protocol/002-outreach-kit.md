# Outreach kit for owner task 002 — text to send, and where to look

**Written:** 2026-12-05
**By:** programme architect
**Companion to:** [`002-m6-participant-recruitment.md`](./002-m6-participant-recruitment.md),
which says *who* and *why*. This file is the part that was still on the
owner's desk only because nobody had drafted it: **the messages themselves,
and where the people plausibly are.**

**The owner's single entry point is now
[`002-owner-run-sheet.md`](./002-owner-run-sheet.md)**, which cites §1–§3 of this
file for the texts and §6 for where Persona B is.

**What is still irreducibly the owner's:** choosing who to approach, sending
it, and sitting the sessions. Nothing else here needs them.

Every draft is in **English and Japanese**. Send either as it stands or edit
freely — the voice is yours, and only the constraints in §4 are load-bearing.
Replace `<your name>` and leave your own signature; **no address of yours is
written into these drafts.**

---

## 1. First contact

Asks for interest and assigns the persona in one question. Nothing about the
interface, because the first screen is under test.

### EN

> **Subject:** 75 minutes of your time, watching you use something new
>
> Hello —
>
> I maintain apimock-rs. I have built a desktop interface for it and I need to
> watch two people who have never seen it try to use it. You came to mind
> because of your work with apimock-rs itself.
>
> What it involves: about **75 minutes**, in person or over a screen share with
> audio, on Linux. I give you a handful of realistic tasks, you do them and
> think aloud, and I watch and take notes. Nothing to prepare and nothing to
> install — it is a **mockup**: it opens no files and starts no server, so
> nothing you do can break anything.
>
> **I am testing the interface, not you.** Where you get stuck is the useful
> part; that is the whole reason for the session. You can stop at any point,
> and you can tell me to strike anything from my notes.
>
> If one of you is comfortable driving entirely by keyboard, I would also like
> a **second, shorter sitting of about 40 minutes** for that — either after a
> break or on another day. I am asking for both now rather than coming back to
> you later.
>
> One question so I know which session fits you: **have you ever written
> apimock-rs TOML by hand, or have you only used it through someone else's
> configuration?** Either answer is useful — they are two different sessions.
>
> And one favour if you are interested: **please don't go looking for the
> project before we meet.** The first thing you see on screen is itself part
> of what I am measuring, and I cannot get that moment back.
>
> — `<your name>`

### JA

> **件名:** 新しいツールを触っていただく 75 分のお願い
>
> お世話になっております。
>
> apimock-rs を開発している `<your name>` です。このたび apimock-rs の
> デスクトップ画面を作りました。まだ誰にも見せていない状態で、初めて触る方が
> どう使うかを実際に拝見したく、apimock-rs を使われている方としてご連絡しました。
>
> 内容は **75 分程度**、対面または音声つきの画面共有で、Linux 上で行います。
> こちらで現実的な作業をいくつかお渡ししますので、声に出して考えながら
> 進めていただき、こちらは見てメモを取るだけです。**事前の準備も
> インストールも不要**です。**モックアップ**なので、ファイルを開くことも
> サーバを起動することもなく、何をしても壊れません。
>
> **試しているのは画面のほうで、お使いになる方ではありません。** 詰まった
> 箇所こそが知りたいことで、そのためのセッションです。途中でやめていただいて
> 構いませんし、メモから削ってほしい部分があればおっしゃってください。
>
> もしキーボードだけで操作されるのに慣れていらっしゃれば、そのための
> **40 分程度の短い 2 回目**も、休憩後か別日にお願いできれば幸いです。
> 後から追加でお願いするのは避けたいので、今まとめてお伺いしています。
>
> どちらのセッションに当たるかを決めるため、ひとつだけ伺います。
> **apimock-rs の TOML をご自身で手書きされたことはありますか。それとも
> 他の方が用意した設定を通して使われただけでしょうか。** どちらでも結構です。
> 別々のセッションになるだけです。
>
> ご関心をお持ちいただけた場合のお願いです。**当日までプロジェクトを
> 探さないでいただけますか。** 最初に画面に出るものそのものが測定の対象で、
> その瞬間は一度しか得られません。
>
> `<your name>`

---

## 2. Screening, once they are interested

Three questions. The persona question is already answered by §1. Send as a
short message; do not explain what each one is for.

### EN

> Three quick things before we book:
>
> 1. Have you come across any code, design notes or issue discussion for a
>    **desktop front-end** for apimock-rs — anywhere, even in passing?
> 2. Are you comfortable reading an HTTP request and a JSON body?
> 3. Do you normally work on Linux, and can you sit at a Linux desktop for the
>    session?

### JA

> ご予約の前に、3 点だけ確認させてください。
>
> 1. apimock-rs の **デスクトップ画面** について、コード・設計メモ・issue での
>    やりとりなどを、どこかで目にされたことはありますか。少しでも結構です。
> 2. HTTP リクエストと JSON のボディを読むことに抵抗はありませんか。
> 3. 普段 Linux をお使いで、セッション当日も Linux のデスクトップに
>    お座りいただけますか。

**How to read the answers.** A yes to 1 **disqualifies** — see §4. A no to 2
means Persona A's findings would be about HTTP rather than about the
interface. A no to 3 is logistics, not the person.

---

## 3. Booking confirmation

Send once a slot is agreed. This is where the one-shot rule gets stated
plainly, because it is the easiest thing to lose by accident.

### EN

> Confirmed for `<date, time>`, `<place or call link>`. About 75 minutes, plus
> 15 minutes while I set up before you arrive.
>
> Nothing to bring and nothing to read. Two requests:
>
> - **Please don't look for the project, or ask me for a screenshot, before we
>   start.** Your first look at the screen is the measurement.
> - **Please don't prepare.** Coming in cold is the point.
>
> On the day: I will give you tasks one at a time and ask you to say what you
> are thinking as you go, including when something is confusing. I will not
> help unless you are truly stuck, and that is not me being unkind — a rescue
> deletes the finding.
>
> You can stop whenever you like, for any reason or none. Afterwards I will
> ask one or two general questions about how the thing looked to you. I keep
> written notes, not a recording, unless you would rather I recorded and you
> tell me so. **Anything you ask me to strike, I strike.**
>
> I cannot promise that everything you find will be changed — some of it will
> be deliberately left for later — but all of it gets written down and read.

### JA

> `<日時>`、`<場所または通話リンク>` で確定いたしました。所要 75 分程度、
> その前にこちらの準備が 15 分ほどあります。
>
> お持ちいただくもの、お読みいただくものはありません。2 点だけお願いです。
>
> - **当日まで、プロジェクトを探したりスクリーンショットを求めたりしないで
>   いただけますか。** 最初にご覧になる画面そのものが測定対象です。
> - **準備もなさらないでください。** 何も知らない状態で来ていただくことに
>   意味があります。
>
> 当日は作業をひとつずつお渡しし、進めながら考えていることを声に出して
> いただきます。分かりにくいと感じた箇所もそのままおっしゃってください。
> 本当に行き詰まるまでこちらからは手を出しませんが、冷たくしているのでは
> ありません。助けてしまうと、その発見が消えてしまうためです。
>
> 理由の有無を問わず、いつでも中断して構いません。終わりに、全体の見え方に
> ついて 1〜2 問だけ一般的な質問をします。記録は手書きのメモのみで、録画は
> ご希望がなければ行いません。**削ってほしいとおっしゃった内容は削ります。**
>
> 見つかったことすべてを直すとはお約束できません。意図的に後回しにするものも
> あります。ただし、すべて記録し、読みます。

---

## 4. The constraints these drafts are obeying

Edit the wording freely; keep these, because each one protects a measurement
MK-056 depends on.

| Constraint | Where it comes from | What breaks without it |
|---|---|---|
| **No feature name, no mode name, no "it has a …"** | task 002, *Do not say* | The first screen is scenario 2's entry state. Naming a mode supplies the answer to the question the screen is being tested on. |
| **Nothing about text size, colour or contrast** | MK-056 decision 6 amendment | The readability probe only means something unprompted. Mention it and they look for it, and the answer is worthless. |
| **Not a promise that findings get fixed** | task 002, *Do not say* | Deferral under decision 8 is a real outcome; a promise you do not control costs more than it buys. |
| **"Testing the interface, not you"** stated explicitly | MK-056 §3, facilitator rules | A participant who feels examined stops narrating, and think-aloud is the instrument. |
| **The right to stop and to strike** stated before the session, not after | task 003 §7, which has a strike section in the log | Consent that arrives after the observation is not consent. |
| **"Don't go looking for the project"** | task 002, the one-shot rule | Two first-boot observations exist in the whole programme. A candidate who browses the repository has spent theirs. |

---

## 5. An amendment this kit forced — task 002's screening question 2

**Question 2 as written names the repository**: *"Have you looked at the
apimokka repository — code, RFCs, or issues?"* That contradicts the same
document's own rule two sections later, **do not say what it is called**, and
it does so at the worst moment: in writing, before the session, to someone who
can search.

§2 above asks the same exclusion without supplying the name — *any code,
design notes or issue discussion for a desktop front-end for apimock-rs* —
which is strictly better, because a candidate who has seen it will recognise
the description, and one who has not learns nothing to go and find.

It cannot be closed completely: the invitation comes from the owner's own
identity, and anyone curious can follow that to a public repository. **So the
control is the request in §1 and §3, not secrecy.** Asked plainly, with the
reason given, it is likely to be honoured; unasked, it is certain not to be.

**Task 002's §Screening is amended to point here.**

---

## 6. Where Persona B plausibly is

Persona A is easy: anyone who understands HTTP and JSON and has not used
apimock-rs. **Persona B is the scarce one** — someone who has hand-written
apimock-rs TOML — and that population is small and public. Searches, roughly
in order of how well they discriminate:

| Where | What to look for | Why it discriminates |
|---|---|---|
| apimock-rs's own issues and discussions | anyone who posted a **TOML snippet of their own** | Hand-written configuration is the persona definition, stated in their own words. The strongest signal there is. |
| apimock-rs's issue and PR authors generally | questions about matching, precedence, delays | Someone who has hit the semantics has the engine's model in their head, which is what session 2 tests. |
| Code search for apimock-rs config filenames and keys | a committed config in a public repository | Proves use, not depth. Treat as a candidate, then let §1's one question sort it. |
| crates.io reverse dependencies, and forks | maintainers of anything built on it | Often deeper than ordinary users; also more likely to have seen the repository, so §2's question 1 matters most here. |
| Japanese-language blog posts and Zenn/Qiita articles mentioning apimock-rs | a walkthrough with configuration in it | Session 2 runs in Japanese, so a JA-speaking Persona B is worth more than an EN one. |

**Two cautions, and they are the reason this section lists places rather than
people.**

- **Everyone excluded by question 1 is concentrated here.** The better someone
  looks on this list, the likelier they have already seen the GUI work. Screen
  before you invest.
- **I have not compiled names.** Pulling a list of identifiable individuals out
  of public activity so they can be cold-contacted is a different act from
  describing where to look, and it is yours to decide and to do, not mine to
  pre-stage. The queries above get you to the same place in a few minutes, with
  the judgement left where it belongs.

**If Persona B cannot be found at all**, say so rather than relaxing the
definition: the fallback is a decision about MK-056's coverage, not a
recruitment problem to solve quietly. Persona B answers the one question no
one else can — *does the model this interface presents match the model the
engine has* — and a second Persona A in that seat produces a session that
looks complete and measures nothing new.
