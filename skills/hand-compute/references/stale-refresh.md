# Stale refresh example

Use this example when a concrete ordering trace would help explain a race. It illustrates one possible schedule, not proof about every schedule.

**Example: an optimistic save clobbered by a stale refresh.** Bug report: "I add an item and click save, and sometimes it disappears from my list a moment later."

*Narrative form.* What a model tends to produce when "walking through" the bug:

> The user adds item c and clicks Save. The client optimistically updates its UI to show [a, b, c] and fires POST /save. The server receives the request, applies the mutation, and items are now [a, b, c] on both sides. Around the same time, an earlier background refresh resolves and the client applies it. The refresh should be returning the current items, so the UI stays consistent at [a, b, c].

This sounds careful, but it reaches the wrong answer. "The refresh should be returning the current items" glides over the question: *when did the refresh actually capture its snapshot?* If it was in flight before the POST, its snapshot is stale. The narrative voice lets you assume the happy answer without checking.

*Stateful form.* The same bug, hand-computed:

```
t=0  a background refresh GET /items fired on page load is already in flight;
     the server already read { rev: 1, items: [a, b] } for it; response in transit

     user adds item c and clicks Save
     client = { status: idle, items: [a, b], pending: false }
     server = { rev: 1, items: [a, b] }

t=1  client POST /save (optimistic: items already show [a, b, c])
     client = { status: saving, items: [a, b, c], pending: true }
     server applies mutation
     server = { rev: 2, items: [a, b, c] }

t=2  POST response reaches client
     client = { status: idle, items: [a, b, c], pending: false }
     (the save looks successful; user sees their item)

t=3  the in-flight GET response from t=0 finally arrives
     snapshot: { rev: 1, items: [a, b] }   (stale: captured before the POST)
     client applies → client.items = [a, b]
     ⚠ item c just vanished; a stale in-flight refresh clobbered the committed state
```

The explicit version can't skip the question the narrative version glosses: at t=3, what does the refresh's snapshot actually contain? You're forced to write its `rev` and `items`, and the stale-rev race becomes unmissable. Notice what the explicit trace reveals that the narrative version couldn't: the bug requires the stale GET to arrive *after* the POST response. Otherwise the POST's fresh state would overwrite the clobber. That ordering constraint matches the user's "sometimes it disappears a moment later" report. The `⚠` marks the moment the invariant breaks.

Now propose the fix: have the client drop refresh responses whose `rev` is older than its last applied state, *or* abandon in-flight refreshes when it issues an optimistic mutation. Pick one, then re-walk the same trace with the fix applied to confirm t=3 no longer clobbers, and then walk the adjacent phases (what if two optimistic mutations overlap? what if the GET arrives between t=1 and t=2?) before writing any code.
