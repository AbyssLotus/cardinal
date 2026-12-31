//! Fact-type declarations owned by the Living Systems domain, and the cross-domain reads it
//! consumes (Appendix A; Vol. III Ch. 12 §12.1).
//!
//! One fact, one owner (Appendix A). Living Systems owns vital state; the temperature and
//! containment it reads are Physical Reality's, consumed by their stable ids — published
//! contracts, not imports. This crate has ZERO code dependency on the physical crate
//! (Vol. III Ch. 12, invariant 1); the two domains meet only in committed reality.

use kernel::fact::FactType;

/// How thick the smoke is in a walled place — **Physical Reality's** (Amendment A-32), read where
/// an organism is, to judge what breathing it does.
pub const SMOKE: FactType = FactType::new("physical.environment.smoke");

/// An organism's body heat, as fixed-point centidegrees Celsius — vital-state physiology
/// (Vol. III Ch. 2, vital state), the substrate of the "warmth" need that tracks the
/// environment. Owned by Living Systems; fixed-point, not float (Vol. V Ch. 4).
pub const BODY_HEAT: FactType = FactType::new("living.vital.body_heat");

/// How far an organism can see, in centimetres — its first sensory capability (Vol. III Ch. 2
/// §2.2; Amendment A-8). What it can perceive, never what it knows: Physical Reality reports
/// what lies in view within this range, and the information layer decides what is observed.
pub const SIGHT_RANGE: FactType = FactType::new("living.sense.sight_range");

/// How strong an organism is, in hundredths of a percent — a physical capability (Vol. III Ch. 2:
/// "strength, speed, stamina as biological facts"; Amendment A-27). Physical Reality reads it to
/// judge how hard a blow lands.
pub const STRENGTH: FactType = FactType::new("living.capability.strength");

/// How tired an organism is, in hundredths of a percent (0 rested, 10000 exhausted) — a need
/// (Vol. III Ch. 2 §2.4; Amendment A-10): it rises while the organism is awake and falls while it
/// rests, at rates the world declares.
pub const FATIGUE: FactType = FactType::new("living.vital.fatigue");

/// How hungry an organism is, in hundredths of a percent (0 fed, 10000 starved) — a need
/// (Amendment A-16): it rises at the world's rate, and eating lowers it by the food's nutrition.
pub const HUNGER: FactType = FactType::new("living.vital.hunger");

/// How ill an organism is (Amendment A-115), in hundredths of a percent; nothing, while it is well.
pub const SICKNESS: FactType = FactType::new("living.vital.sickness");
/// The course its illness takes: `[as bad as it will get, whether it is getting better, when it began,
/// in milliseconds]`.
pub const COURSE: FactType = FactType::new("living.vital.sickness.course");
/// Until when, in milliseconds, it cannot fall ill again.
pub const IMMUNE: FactType = FactType::new("living.vital.immune");
/// A decider's intent to look after someone — a fact about a pair, open to any decider.
pub const ACT_TEND: FactType = FactType::new("living.act.tend");
/// That someone was looked after, by whom (a fact about a pair): the tick of it.
pub const TENDED: FactType = FactType::new("living.vital.tended");
/// How much of its vigour old wounds have taken for good (Amendment A-116).
pub const INJURY: FactType = FactType::new("living.vital.injury");
/// How much of the strength and pace it was made with it has.
pub const VIGOUR: FactType = FactType::new("living.capability.vigour");
/// How strong it would be with all its vigour.
pub const BUILD: FactType = FactType::new("living.capability.build");
/// When an organism was born, in milliseconds of the world's time; before it began, less than nothing
/// (Amendment A-117).
pub const BORN: FactType = FactType::new("living.vital.born");
/// How far from grown a child is, in hundredths of a percent; nothing, of the grown.
pub const YOUTH: FactType = FactType::new("living.vital.youth");
/// Too young to walk.
pub const INFANT: FactType = FactType::new("living.vital.infant");
/// Dying of old age.
pub const FAILING: FactType = FactType::new("living.vital.failing");
/// Whether it can bear children (Amendment A-118).
pub const BEARS: FactType = FactType::new("living.capability.bears");
/// Expecting a child: `[when, in milliseconds, by whom, 0]`.
pub const EXPECTING: FactType = FactType::new("living.vital.expecting");
/// Just born: who bore it. Every domain gives it what is theirs the tick after.
pub const BIRTH: FactType = FactType::new("living.birth");
/// Whose child it is (a fact about a pair: the child, and each parent).
pub const PARENT: FactType = FactType::new("living.parent");
/// What ages and families come to (Amendments A-117, A-118).
pub const LIVES: &[FactType] = &[
    BORN, YOUTH, INFANT, FAILING, BEARS, EXPECTING, BIRTH, PARENT,
];
/// What illness, wounds and the care of them come to (Amendments A-115, A-116).
pub const AILMENTS: &[FactType] = &[
    SICKNESS, COURSE, IMMUNE, ACT_TEND, TENDED, INJURY, VIGOUR, BUILD,
];

/// How restless one with a craft is for want of it (Amendment A-58): a level, in hundredths of a
/// percent, rising away from the work of one's post and falling at it.
pub const RESTLESSNESS: FactType = FactType::new("living.vital.restlessness");

/// How much a unit of a material feeds a body — **Physical Reality's** material property.
pub const MATERIAL_NUTRITION: FactType = FactType::new("physical.material.nutrition");

/// How alive an organism is, in hundredths of a percent (Amendment A-10): harmed by cold and by
/// falls, recovering slowly when nothing harms it. Death is this reaching zero — an event, not a
/// flag (Vol. III Ch. 2 §2.8, invariant 1); from then on the organism's processing stops.
pub const HEALTH: FactType = FactType::new("living.vital.health");

/// A decider's intent that an organism rest (Appendix A, Ruling 15): a boolean, open to any
/// decider. Living Systems carries it out only for a body that is still.
pub const REST: FactType = FactType::new("living.act.rest");

/// The tick of the last fall this domain has judged, so each fall harms once (Amendment A-10).
pub const FALL_JUDGED: FactType = FactType::new("living.vital.fall_judged");

/// A need that arose (Amendment A-11): a fact about a pair — the organism, and what the need is
/// about — whose value is how strongly it is felt, in hundredths of a percent.
pub const NEED: FactType = FactType::new("living.need");

/// What kind of need that is (a fact about a pair): an entity the world declares, carrying the
/// kind's rules below.
pub const NEED_KIND: FactType = FactType::new("living.need.kind");

/// What makes a kind of need arise: [`ARISES_FROM_BOND`] or [`ARISES_FROM_DEPENDENCE`].
pub const KIND_ARISES: FactType = FactType::new("living.need_kind.arises");
/// What meets it: [`MET_BY_PRESENCE`] or [`MET_BY_DOSE`].
pub const KIND_MET_BY: FactType = FactType::new("living.need_kind.met_by");
/// How much it grows per hour while unmet, in hundredths of a percent.
pub const KIND_RISE: FactType = FactType::new("living.need_kind.rise");
/// How much it eases per hour while met.
pub const KIND_EASE: FactType = FactType::new("living.need_kind.ease");
/// How much health it costs per hour, felt in full.
pub const KIND_HARM: FactType = FactType::new("living.need_kind.harm");

/// A kind of need that arises from a bond to someone (Society's).
pub const ARISES_FROM_BOND: i64 = 1;
/// A kind of need that arises from a dependence on something (Amendment A-13).
pub const ARISES_FROM_DEPENDENCE: i64 = 2;
/// A kind of need met by its object's presence: in the same place, or in view.
pub const MET_BY_PRESENCE: i64 = 1;
/// A kind of need met by a dose of its object (Amendment A-13).
pub const MET_BY_DOSE: i64 = 2;

/// How dependent an organism is on a substance (Amendment A-13): a fact about a pair — the
/// organism, and the material — in hundredths of a percent.
pub const DEPENDENCE: FactType = FactType::new("living.dependence");

/// The tick of the last consumption this domain has judged, so each dose acts once.
pub const DOSE_JUDGED: FactType = FactType::new("living.vital.dose_judged");

/// For a kind that arises from dependence: the dependence past which it comes into being.
pub const KIND_ABOVE: FactType = FactType::new("living.need_kind.above");

/// What a body last consumed — **Physical Reality's** report.
pub const CONSUMED: FactType = FactType::new("physical.body.consumed");
/// What a thing is made of — **Physical Reality's** (a set of materials).
pub const MADE_OF: FactType = FactType::new("physical.material.made_of");
/// How strongly a dose of a material acts — **Physical Reality's** material property.
pub const MATERIAL_POTENCY: FactType = FactType::new("physical.material.potency");
/// How much dependence a dose builds — **Physical Reality's** material property.
pub const MATERIAL_HABIT: FactType = FactType::new("physical.material.habit");

/// A bond between two persons — **Society's** (a fact about a pair).
pub const SOCIETY_BOND: FactType = FactType::new("society.bond");

/// What a body could see — **Physical Reality's**.
pub const IN_VIEW: FactType = FactType::new("physical.sense.in_view");

/// The full measure of a need or of health, in hundredths of a percent.
pub const FULL: i64 = 10_000;

/// How hard a body was struck by something falling on it, as the height of a fall that would
/// strike as hard — **Physical Reality's** report (Amendment A-31), judged as a fall would be.
pub const IMPACT: FactType = FactType::new("physical.body.impact");

/// The tick of the last impact this domain has judged, so each strikes once.
pub const IMPACT_JUDGED: FactType = FactType::new("living.vital.impact_judged");
/// How hard blows landed on a body — **Physical Reality's** (Amendment A-59).
pub const BLOW: FactType = FactType::new("physical.body.blow");
/// The tick of the last blows judged (Amendment A-59).
pub const BLOW_JUDGED: FactType = FactType::new("living.vital.blow_judged");

/// How much heat from fire a body is taking — **Physical Reality's** report (Amendment A-28),
/// consumed by id to judge burns (Appendix A, Ruling 9).
pub const HEAT_EXPOSURE: FactType = FactType::new("physical.body.heat_exposure");

/// How far a body fell in its most recent fall, in centimetres — **Physical Reality's** report,
/// consumed by id to judge the harm (Appendix A, Ruling 9).
pub const FALL_HEIGHT: FactType = FactType::new("physical.body.fall_height");

/// The end of a moving body's current segment — **Physical Reality's**; present while it moves.
pub const MOTION_TARGET: FactType = FactType::new("physical.motion.target");

/// Where a body has been asked to travel — **Physical Reality's** intent; present while it goes.
pub const TRAVEL_TO: FactType = FactType::new("physical.travel.to");

/// An entity's immediate container — **Physical Reality's** fact (Appendix A), consumed here
/// by its stable id to learn which region an organism inhabits. Naming an id is not
/// importing code (Vol. III Ch. 12 §12.1).
pub const CONTAINED_IN: FactType = FactType::new("physical.space.contained_in");

/// Ambient temperature of a region — **Physical Reality's** fact (Appendix A), consumed here
/// by its stable id. If no enabled domain owns a consumed id, package validation catches the
/// dangling read (Vol. IV Ch. 2).
pub const AMBIENT_TEMPERATURE: FactType = FactType::new("physical.environment.temperature");

/// A climate's wind, cm/s — **Physical Reality's** (Amendment A-38).
pub const WIND_SPEED: FactType = FactType::new("physical.environment.wind_speed");

/// Whether a place is walled — **Physical Reality's**: no wind blows in it.
pub const ENCLOSED: FactType = FactType::new("physical.space.enclosed");

/// How open a place is to the sky — **Physical Reality's**: a walled place declared exposed lets
/// that share of the wind in.
pub const EXPOSURE: FactType = FactType::new("physical.space.exposure");

/// How wet a body is — **Physical Reality's** (Amendment A-38).
pub const WETNESS: FactType = FactType::new("physical.body.wetness");

/// Absolute zero in centidegrees Celsius (−273.15 °C) — the floor below which body heat is
/// physically meaningless. The Validate stage rejects any resolved body heat beneath it.
pub const BODY_HEAT_FLOOR_CENTI_C: i64 = -27315;

/// How lonely a mind is for want of anyone to talk to (Amendment A-61): a level (A-20).
pub const LONELINESS: FactType = FactType::new("living.vital.loneliness");
/// Whom one last had a word with — **the information layer's**.
pub const TALKED: FactType = FactType::new("info.self.talked");
/// What a mind is like; those who have one talk — **its own**.
pub const TEMPERAMENT: FactType = FactType::new("mind.temperament");

/// How angry a mind is with someone (Amendment A-60): a fact about a pair, a level (A-20).
pub const ANGER: FactType = FactType::new("living.feeling.anger");
/// How grateful a mind is to someone: a fact about a pair, a level.
pub const GRATITUDE: FactType = FactType::new("living.feeling.gratitude");
/// How guilty a mind feels over someone it has wronged: a fact about a pair, a level.
pub const GUILT: FactType = FactType::new("living.feeling.guilt");
/// How a mind grieves for someone dead: a fact about a pair, a level.
pub const GRIEF: FactType = FactType::new("living.feeling.grief");
/// How ashamed a mind is that others know what it did (Amendment A-107): a level.
pub const SHAME: FactType = FactType::new("living.feeling.shame");
/// How much one wants what one wants of one's life — **Minds'** (Amendment A-113): a level.
pub const YEARNING: FactType = FactType::new("mind.yearning");
/// How content one still is to have got it — **Minds'**: a level.
pub const FULFILMENT: FactType = FactType::new("mind.fulfilment");
/// Who could hear one — **the information layer's**.
pub const IN_EARSHOT: FactType = FactType::new("info.in_earshot");
/// What a mind makes of someone's word (Amendment A-106) — **the information layer's**.
pub const TRUST: FactType = FactType::new("info.trust");
/// How proud a mind is of the good it has done: a level.
pub const PRIDE: FactType = FactType::new("living.feeling.pride");
/// How things have been going for a person, all in all (Amendment A-101): from −10,000 to 10,000.
pub const MOOD: FactType = FactType::new("living.vital.mood");
/// How afraid a mind is of someone (Amendment A-87): a fact about a pair, a level.
pub const FEAR: FactType = FactType::new("living.feeling.fear");
/// How a mind does things, `[style, dial, 0]` — **decision systems'** (Amendment A-51).
pub const STYLE: FactType = FactType::new("mind.style");
/// Every feeling.
pub const FEELINGS: &[FactType] = &[ANGER, FEAR, GRATITUDE, GUILT, GRIEF, PRIDE, SHAME];

/// A tale a mind believes — **the information layer's** (Amendment A-59).
pub const TALE: FactType = FactType::new("info.belief.tale");
/// What a tale says was done — **the information layer's**.
pub const TALE_KIND: FactType = FactType::new("info.tale.kind");
/// Who did it, in a tale — **the information layer's**.
pub const TALE_BY: FactType = FactType::new("info.tale.by");
/// To whom, in a tale — **the information layer's**.
pub const TALE_TO: FactType = FactType::new("info.tale.to");
/// The thing, or whom, it was about, in the tale — **Information's**.
pub const TALE_OF: FactType = FactType::new("info.tale.of");
/// What it was done amid (Amendment A-134) — **Information's**.
pub const TALE_AMID: FactType = FactType::new("info.tale.amid");
/// What someone makes of having been cast out (Amendment A-137): `[how, by whom, whom they wronged]` —
/// **Minds'**.
pub const EXILED: FactType = FactType::new("mind.exiled");
/// What someone holds to (Amendment A-134) — **Culture's**.
pub const CULTURE_KEEPS: FactType = FactType::new("culture.keeps");
/// How fond a mind is of another — **the information layer's**.
pub const AFFECTION: FactType = FactType::new("info.affection");
/// How much each motive matters to a mind — **its own**.
pub const MOTIVE: FactType = FactType::new("mind.motive");

/// Every fact type of needs that arise and their kinds (Amendment A-11).
pub const NEED_FACTS: &[FactType] = &[
    DEPENDENCE,
    DOSE_JUDGED,
    KIND_ABOVE,
    NEED,
    NEED_KIND,
    KIND_ARISES,
    KIND_MET_BY,
    KIND_RISE,
    KIND_EASE,
    KIND_HARM,
];
