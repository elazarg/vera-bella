# The first three days

Start with one short field encounter in an existing pack and two desk or handover scenes playable from these cards. The field encounter tests historical generalisation. The cards test what makes a person worth playing even when they cannot see most of the world. Only the relay needs a live control adapter this week. [Roadmap](DIVERSIFICATION-ROADMAP.md) · [Evidence catalogue and review method](DIVERSIFICATION-SOURCES.md)

## Today · a new field episode with the existing Napoleonic engine

**The orchard at Hougoumont, 18 June 1815.** Build a short, geographically bounded encounter on the farm’s edge. From one person’s place, can they keep up with their group, see whether its leader is still there, and tell another person where they last saw it? The player can remain with the group, carry a report or try to find someone. Those choices should change who receives the news, how old it is, and whether the person remains with their companions. The opposing group acts through the existing simulation. The first version can run both groups under AI and expose the same person in a replay.

1. Start from the Maida TOML and the formed-body definitions. Write down which aspects transfer (period movement, fatigue, message carriage, local visibility) and which need fresh evidence (roster, languages, organisation, dress, boundaries and degree of enclosure). Use anonymous participants and declare approximations until names and roles have a source. Keep the original pack parameters as the first comparison. [Maida](../data/eras/napoleonic/scenarios/maida-1806.toml) · [Pack authoring](../docs/11-scenario-authoring.md)
2. Sketch the occupied landscape from two kinds of evidence. The excavation report identifies a rebuilt wall; a modern aerial trace alone would put unjustified precision into the map. Siborne’s later model was assembled through a selective questionnaire. Use it as a dated interpretation, with an alternate boundary where the evidence warrants one. [Field report, p. 7](https://www.waterloouncovered.com/wp-content/uploads/2025/05/Waterloo-Uncovered-2018-Activity-Report.pdf#page=7) · [National Army Museum model and provenance](https://collection.nam.ac.uk/detail.php?acc=1975-05-56-1)
3. Deliver a 10–20 simulated-minute *authored* encounter, one annotated map, and two views of the same episode. The individual view can be wrong about the rest of the group. The debrief shows when their view changed and why. Log time separated and report arrival, leaving the winning side free. Label the terrain reconstruction and timing separately. Do not promote the result beyond a sketch until a dated passage or independent material trace constrains the claim being made.

If the available formed-body code cannot express the groups’ behavior in enclosed ground, keep that failed transfer as a result. Run an open-ground fragment at the same site to distinguish trouble with the landscape from trouble with the period model. One afternoon should buy a new question and a short replay. A reconstruction of the day’s battle is a later project.

## Play now · one letter at Vindolanda

**Setting.** Tablet 343, dated by context to AD 104–120, has Octavius writing to Candidus about grain, money, a wagon and animals he is reluctant to send on bad roads. The editors leave the men’s status and Octavius’s location open. Play the recipient for one handover. The duration, the presence of a waiting carrier and the available wagon in this card are authored assumptions. [Tablet, edition, translation and commentary](https://romaninscriptionsofbritain.org/inscriptions/TabVindol343)

| Turn | What the recipient has | Choice and consequence |
|---|---|---|
| A letter arrives | Octavius reports a purchase and asks for help. The letter is in hand. The grain is elsewhere. | Record the report, ask the carrier what they personally saw, or prepare a reply. A carrier repeating the letter adds no second observation. |
| Another claimant asks for the wagon | The local yard has one available wagon in this sketch. The player does not know the state of the distant road from observation. | Release it and give the carrier a receipt, or keep it and send an explanation. Release ends local availability immediately. Goods enter the destination account only when someone accepts them there. |
| The shift ends | The recipient has one outgoing message or an outstanding request. The sender may still expect a different outcome. | Each player writes what their person could promise the next shift and what remains uncertain. Reveal custody and the message history. Replay with the other choice. |

**First implementation.** Use two people, one claim, one asset and a carrier. Reuse the message delivery lifecycle; add durable contents, custody and a record of acceptance. A new Roman pack is useful when ordinary actions and occupations can be represented honestly. The paper card works without assigning these historical people modern military ranks.

**Transfer test.** A clerk in Fustat in 1098 still expected a pepper shipment that had already sunk. Can the same interface leave the clerk’s expectation intact when the world records the loss? The Cairo Geniza document concerns merchants and different institutions. It tests the distinction between goods and knowledge of goods across a large historical gap. [Princeton Geniza Project, T-S 28.22](https://geniza.princeton.edu/en/documents/5358/)

## Play now · the Washington receiving desk

**Setting.** A printed telegram records City Point, 12:30 p.m., 1 February 1865 and receipt at Washington at 2:30 p.m. Play the receiving clerk, with a second person or a scripted AI handling the other office. The original item is about negotiations. Its times document a particular dispatch; it does not record the clerk’s private thoughts or the President’s reading time. [Congressional document, printed p. 6](https://www.govinfo.gov/content/pkg/SERIALSET-01229_00_00-009-0059-0000/pdf/SERIALSET-01229_00_00-009-0059-0000.pdf#page=6)

| Clock on the receiving desk | Player can see and do | Debrief can additionally show |
|---|---|---|
| 12:30 | The desk’s own register. An expected reply may be outstanding. Choose whether to send a status enquiry or wait. | A dispatch at the originating office, with an attributed time. |
| 1:30, authored decision point | A colleague asks whether there has been an answer. Reply “pending,” check the register, or forward a qualified update. The content of the undelivered dispatch stays hidden. | Which office had the information, and the cost of any extra enquiry in this run. |
| 2:30 | The office can log the received dispatch. The printed record marks it as enciphered. Pass it to the authorised reader or hold it to check the reference; make access to its contents a separate event. | Distinct times for receipt, decoding, handover and reading. Any unsourced decoding interval is an authored assumption. |

**A pass** is a trace in which the receiving player cannot reveal the unseen answer and a later player can reconstruct the chain of knowledge. **A historical test** is a different dated exchange that was withheld while choosing the model. Imposing this telegram’s time of receipt checks the interface only. Fast-forward through idle periods and pause at decisions; two simulated hours need not occupy two hours at the keyboard. An actor’s earlier request can produce a different subsequent history, labelled counterfactual.

## Days 1–3 · turn the relay into a live seat

Use the existing message-relay scenario for the first implementation. It already has a known sender, recipient, event ordering and tests. Pin new content to a revision and give one person ownership of the small shared interface. Research and scenario authoring can proceed independently. [Relay fixture](../crates/sim/tests/relay.rs#L54) · [Controller contract](../crates/core/src/control.rs#L253) · [Current seat hook](../crates/sim/src/kernel.rs#L253)

| Implement in order | Check it through normal play |
|---|---|
| One local live view and a pause/step loop. Expose own position, condition, current task, observed people, received messages and available actions. Use a restricted representation of map knowledge; the internal observation contains a map reference and the scenario seed. | Change an unseen fact and compare the two player views up to the first possible observation. The post-run inspector can explain differences afterward. |
| Accept human or AI input tagged with seat identity and simulation tick. Arbitrate through the existing person-action path; show pending, accepted or refused and a reason available to that person. Define an idle input and a late input. | Feed the same recorded choices through the human adapter and script adapter. Event order and resulting actions match. A slow client can return to AI control or pause under the chosen local play policy. |
| Park the AI controller on takeover and reconcile the intervening messages and active commitments on release. Do not give the returning AI an observer’s reconstruction of events. | Take over with a message pending, hand back after receipt, then replay. Each message has one recipient history; the AI can continue the task. Loss of the role or incapacity ends or transfers control visibly. |

For a first playtest, give a new player three minutes of instruction and ask them who knows what, what they are waiting for, and which action they regret. A successful answer cites something they saw or received. If the only way to understand the scene is to open the omniscient replay, the next work item is the seat display.

## Pick the next day’s work from what failed

| What the first sessions reveal | Next historical episode | Smallest addition worth making |
|---|---|---|
| Actors cannot distinguish an item promised from one received. | Vindolanda, then the Fustat comparison. | Identity, custody and receipts for a single item. |
| The clock works but all offices know the same things. | US telegraph desk, then the Australian Red Cross Doust file. | Attributed reports, local registers, explicit forwarding and a disputed status. |
| The map is credible but everyone behaves as a soldier in two opposing armies. | Lemnos shore reception or a Tlatelolco household water shift. | Unarmed occupations, affiliation separate from hostility, and control of one person with limited authority. |
| The field episode is playable but the distant staff is scenery. | 112th Infantry aid-station handover in the Kommerscheidt area, **4 November 1944, 17:30–19:30**, a proposed two-hour crop around an attested 18:00 arrival and 19:00 departure. | Couple a local handover to what headquarters has actually received. Use the source for the local events; a later divisional record cannot fill in minute-by-minute HQ knowledge. [Morrison report, para. 4](https://achh.army.mil/history/book-wwii-schmidt-morrison/) |
