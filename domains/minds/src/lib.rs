//! # Decision systems — Appendix A, Ruling 14; Amendment A-9
//!
//! Minds that choose from what they believe and act through the intents a player would use. A
//! mind owns what it is committed to — its goal, its plan's next step, its routines — and the
//! trace of why; it reads the information layer's beliefs and its own facts, never reality
//! (Vol. II Ch. 4, invariant 6). The reference mind is deterministic and utility-based
//! (Vol. V Ch. 9 §9.3): see [`think::Think`].
//!
//! **Domains never import domains** (Vol. V Ch. 1 §1.1, rule 2): this crate depends on `kernel`
//! alone, and names beliefs and intents by their published fact ids.

pub mod ambition;
pub mod character;
mod customs;
pub mod gait;
pub mod judge;
pub mod nature;
pub mod politics;
pub mod road;
pub mod schema;
pub mod seam;
pub mod speech;
pub mod think;
pub mod traits;

use kernel::domain::{Domain, ResolveError, Resolved};
use kernel::fact::{Cardinality, FactType};
use kernel::proposal::Change;
use kernel::system::System;
use kernel::time::SimClock;
use kernel::value::Value;
pub use think::MindRules;

/// Decision systems' configuration, all from the world package.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MindsConfig {
    /// The world's clock.
    pub clock: SimClock,
    /// The length of a day, in seconds — for the hours routines keep.
    pub day_seconds: u64,
    /// The rules every mind decides by.
    pub rules: MindRules,
    /// How a resident crossing into the scene is given a mind (Amendment A-24), if the world has
    /// residents.
    pub residents: Option<seam::ResidentMind>,
    /// The kinds of government people know of (Amendment A-129), each as `society.government` is; nought
    /// where there are no more.
    pub governments: [[i64; 3]; politics::GOVERNMENTS],
}

kernel::world_rules! {
    /// What a mind makes of danger (Amendment A-57). Without these, it minds none.
    pub struct SafetyRules in "rules.safety" {
        /// How much heat or smoke a mind of ordinary boldness bears, in hundredths of a percent.
        bear,
        /// How far past that its alarm doubles.
        alarm_doubling,
        /// What it is worth to be out of it, one doubling past.
        alarm_points,
        /// How far it stands clear of a fire that burned it, in centimetres.
        clear_cm,
        /// How many steps away it looks for somewhere safer.
        flee_hops,
    }
}

kernel::world_rules! {
    /// What minds say, and how often (Amendment A-61). Without these, no one speaks.
    pub struct SpeechRules in "rules.speech" {
        /// How long between one thing said and the next, in seconds.
        gap_seconds,
        /// How much something must be worth saying to be said.
        speak_above,
        /// What passing the time is worth, to one not lonely.
        greet_points,
        /// What a tale of something that does not move one is worth telling.
        tale_points,
        /// How many people one tells the same tale.
        tell_times,
        /// How lonely one must be to go looking for company, in hundredths of a percent.
        lonely_above,
        /// What it is worth to ask where there is food; to answer, twice that.
        ask_points,
    }
}

kernel::world_rules! {
    /// When people fall out in words, and when others step in (Amendments A-82, A-83). Without these,
    /// nobody insults anybody, and nobody makes peace.
    pub struct QuarrelRules in "rules.quarrels" {
        /// How roused one must be to insult whom one is angry with, in hundredths of a percent: one's
        /// anger, more for the vengeful and less for the honourable.
        insult_above,
        /// How roused, to threaten them instead: more so for whoever cares for power, and less for whoever
        /// feels for others (Amendment A-91).
        threaten_above,
        /// How fond one must be of both, to speak up to one for the other.
        plead_above,
    }
}

kernel::world_rules! {
    /// What minds make of what is owed between people (Amendment A-62). Without these, no one takes
    /// what is another's, and no one does anything about what was done to them.
    pub struct RegardRules in "rules.regard" {
        /// What it costs an ordinary conscience to take what is another's, in points; twice that, to
        /// strike someone.
        scruple_points,
        /// How guilty one must feel to go and make amends, in hundredths of a percent.
        amends_above,
        /// How angry one must be to go and have it out with someone.
        confront_above,
        /// How angry, for the ordinarily vengeful to think of striking them.
        revenge_above,
        /// How fond one must be of someone to come to blows over what was done to them, and not only to
        /// oneself (Amendment A-127).
        avenge_above,
    }
}

kernel::world_rules! {
    /// What a post nobody holds is worth (Amendment A-65). Without these no one ever takes one up.
    pub struct PostRules in "rules.posts" {
        /// What it is worth to one with none, of ordinary industry.
        post_points,
        /// With less coin than this it is worth twice that.
        poor_below,
        /// How restless one's own post must leave one before one looks at another.
        restless_above,
        /// How many days one gives a new post before looking at another at all.
        settle_days,
    }
}

kernel::world_rules! {
    /// What people say to get something by it (Amendments A-96 to A-98). Without these nobody demands
    /// money with threats, makes up what nobody did, or plots.
    pub struct SchemeRules in "rules.schemes" {
        /// How much more one must care for having things and for power than for others and for honour,
        /// by the four dials, to demand money with threats.
        demand_above,
        /// How many days apart one does.
        demand_days,
        /// How afraid one must be to pay, in hundredths of a percent: of them, and by nature.
        yield_above,
        /// How much of what one has one hands over, in percent.
        share_percent,
        /// How much more, by the same four dials, to do more than threaten.
        make_good_above,
        /// What it is worth to such a one to strike whoever would not pay.
        make_good_points,
        /// How angry one must be to make something up about someone, if honour matters to one half as
        /// much as to most: the less it does, the less angry. Those of ordinary honour never do.
        slander_above,
        /// How many days apart one does, about the same person.
        slander_days,
        /// How far against the head of one's town one must be to plot against them.
        plot_above,
        /// How far, together with what one thinks of whoever asks, to join them.
        join_above,
        /// How fond one must be of someone to ask them.
        confide_above,
        /// How many days a plot lasts.
        plot_days,
    }
}

kernel::world_rules! {
    /// What whoever is cast out of a town does (Amendment A-95). Without these, they stay.
    pub struct ExileRules in "rules.exile" {
        /// What it is worth to get away to another.
        leave_points,
    }
}

kernel::world_rules! {
    /// Who goes when the town comes together (Amendment A-133). Without these, nobody.
    pub struct GuestRules in "rules.guests" {
        /// What it is worth to one of ordinary sociability, for the company.
        go_points,
        /// How much more, when it is about someone one is as fond of as one can be, or grieves for.
        near_points,
        /// What it must be worth to bother.
        care_above,
    }
}

kernel::world_rules! {
    /// Who goes back to a town that cast them out, once it would have them (Amendment A-139). Without these,
    /// whoever belongs nowhere else is of it again, wherever they are.
    pub struct ReturnRules in "rules.returning" {
        /// What it is worth.
        return_points,
        /// How vengeful the bitter must be, to go back for that.
        vengeful_above,
    }
}

kernel::world_rules! {
    /// What it is to know that one is known for no good (Amendment A-136).
    pub struct WatchedRules in "rules.watched" {
        /// How much more it costs a scruple to take what is another's, for one with the worst of names, in
        /// percent: people keep an eye on them.
        theft_percent,
    }
}

kernel::world_rules! {
    /// What minds make of being asked things (Amendment A-63). Without these, no one asks, and no one
    /// does what they are asked.
    pub struct BiddingRules in "rules.bidding" {
        /// How much one must think of someone to bring them what they ask for, in hundredths of a
        /// percent.
        bring_above,
        /// How much, to go along with them.
        follow_above,
        /// How much, to strike someone for them, for one of ordinary conscience.
        strike_above,
        /// What it is worth to do what one agreed to, for someone one thinks the world of.
        duty_points,
        /// How long what one agreed to holds, in seconds.
        lasts_seconds,
        /// What it is worth to bring a hungry friend something to eat.
        kind_points,
    }
}

kernel::world_rules! {
    /// What a mood does to one (Amendment A-101). Without these, nothing.
    pub struct SpiritRules in "rules.spirits" {
        /// How much less work, and whatever else is not pressing, weighs with one in despair, in
        /// percent; and how much more, at the other end.
        listless_percent,
        /// How much sooner one in despair says something in anger, in percent; and how much later, at
        /// the other end.
        temper_percent,
        /// How much more one at one's best thinks of whoever asks something of one, in hundredths of a
        /// percent; and how much less, at one's worst.
        willing,
    }
}

kernel::world_rules! {
    /// What the grieving do (Amendment A-102). Without these, they only talk of it.
    pub struct MourningRules in "rules.mourning" {
        /// How much one must grieve for someone to go and sit with them, in hundredths of a percent.
        mourn_above,
        /// What it is worth, to one who grieves as much as one can.
        mourn_points,
        /// How long one stays, in seconds.
        vigil_seconds,
        /// How much less work, and whatever else is not pressing, weighs meanwhile, in percent, to one
        /// who grieves as much as one can.
        still_percent,
    }
}

kernel::world_rules! {
    /// Who comforts whom (Amendment A-103). Without these, nobody.
    pub struct ComfortRules in "rules.comfort" {
        /// How low someone must seem.
        low_below,
        /// How fond of them one must be.
        fond_above,
        /// What it is worth to go to them, to one who thinks the world of them.
        go_points,
        /// What it is worth to say something, to the same.
        say_points,
    }
}

kernel::world_rules! {
    /// What one's opinion of someone is worth, beside one's liking for them (Amendment A-105). Without
    /// these, nothing.
    pub struct EsteemRules in "rules.esteem" {
        /// How much of one's respect for someone counts, in percent, in what one will do for them.
        willing_percent,
        /// How much of it counts against a plot to be rid of them.
        plot_percent,
        /// How much fonder one must be, to have for one's own someone one takes to have no honour nor
        /// kindness in them at all (Amendment A-125); and less, someone one takes to be all of both.
        no_good,
    }
}

kernel::world_rules! {
    /// What shame does (Amendment A-107). Without these, nothing.
    pub struct DisgraceRules in "rules.disgrace" {
        /// How much less company is worth to the most ashamed, in percent.
        shy_percent,
        /// How much more making amends is.
        amends_percent,
        /// How much nearer to lying about it, for each point of honour that keeps one from it: at most
        /// this many, of a hundred.
        cornered,
    }
}

kernel::world_rules! {
    /// What is done about illness (Amendment A-115). Without these, nothing.
    pub struct NursingRules in "rules.nursing" {
        /// How ill someone must seem, to be looked after.
        ill_above,
        /// How fond of them one must be.
        fond_above,
        /// What it is worth to go to them, were they as ill, and one as fond of them, as can be.
        go_points,
        /// How many hours until one looks in on them again.
        again_hours,
        /// How tired being ill makes one feel, in percent of how ill one is.
        bed_percent,
        /// How tired that is at the most: hungrier than so, one gets up to eat, however ill.
        bed_most,
    }
}

kernel::world_rules! {
    /// How little ones are looked after (Amendment A-119). Without these, they are not.
    pub struct RearingRules in "rules.rearing" {
        /// How many hours until one sees to a little one again.
        every_hours,
        /// What it is worth then; and more, up to four times as much, the longer it is.
        go_points,
        /// How fond of a child not one's own one must be, to do so.
        fond_above,
    }
}

kernel::world_rules! {
    /// What it comes to that some can say no and some cannot, and that some forget (Amendment A-123).
    /// Without these, nobody is a pushover, nor forgetful of what they said they would do.
    pub struct NatureRules in "rules.nature" {
        /// How much readier the softest is than most to do as they are asked, and to give in to
        /// threats, in hundredths of a percent; and how much slower the most stubborn.
        yielding,
        /// How soft one is, in points of the dial below the ordinary, who says yes to what they do not
        /// know how to do, sooner than say so.
        cannot_say_no,
        /// How often the most forgetful forget what they said they would do, in percent.
        forget_percent,
    }
}

kernel::world_rules! {
    /// How what people live through changes them (Amendment A-112), in points of a dial. Without these,
    /// they are always as they were.
    pub struct CharacterRules in "rules.character" {
        /// How much less bold one is, for being struck, threatened, or robbed with threats.
        cowed,
        /// How much more vengeful, for a grave wrong; and how much less honour is to one, cast out.
        embittered,
        /// How much less open, or given to love, for being left, deceived or betrayed.
        guarded,
        /// How much less one feels for others, for having killed.
        hardened,
        /// How much less one seeks company, and feels the more for others, when someone near dies.
        bereaved,
        /// How much kinder one is, for a kindness when one was low.
        softened,
        /// How fond one must be of someone, for their death to change one.
        near_above,
        /// How far from what one was one can come to be.
        most,
        /// How much one becomes what one does (Amendment A-126), when one has done it often enough.
        habit,
        /// How many times that is, of those one remembers.
        habit_times,
        /// How many days until one is a point nearer again to what one was, if nothing keeps one from it.
        mellow_days,
    }
}

kernel::world_rules! {
    /// What people want of their lives (Amendments A-113, A-114). Without these, nothing.
    pub struct AmbitionRules in "rules.ambitions" {
        /// How much a thing must matter to one, of a hundred, to want it for years.
        driven_above,
        /// How much more one wants it for each day without it, in hundredths of a percent.
        yearn_per_day,
        /// How much of the contentment of having it goes in a day.
        content_per_day,
        /// How many days until one wants something else.
        rest_days,
        /// How many days until one gives it up.
        give_up_days,
        /// The least coin that is riches to anyone.
        riches_least,
        /// How many times what one has, to be rich.
        richer_times,
        /// How much one must want to be gone, to go.
        leave_above,
        /// How much more what brings one nearer to it weighs, in percent, wanted as much as can be.
        drive_percent,
        /// How much readier one is to tell someone one loves them, or to plot, in hundredths of a
        /// percent of fondness or of anger.
        eager,
    }
}

kernel::world_rules! {
    /// How people court each other (Amendments A-109 to A-111), in hundredths of a percent of fondness
    /// where nothing else is said. Without these, two become lovers when both are fond enough,
    /// without a word said.
    pub struct CourtingRules in "rules.courting" {
        /// How fond one of ordinary boldness must be of someone to tell them so.
        confess_above,
        /// How much fonder, for each point one is less bold, of a hundred.
        timid,
        /// How fond one must be of whoever tells one so, to have them.
        accept_above,
        /// How many days one waits to say it again, once turned down.
        again_days,
        /// How fond one must be to ask someone to marry one.
        propose_above,
        /// How many days one must have been with them.
        together_days,
        /// How fond one must be to say yes to that.
        marry_above,
        /// What it is worth to say something sweet to whom one could not be fonder of.
        endear_points,
        /// How many days go by between one such word and the next.
        endear_days,
        /// How much fonder of another than of whom one is with one must be, to want them instead.
        stray_margin,
        /// How little one may care for whom one is with before one leaves them.
        leave_below,
    }
}

kernel::world_rules! {
    /// What becomes of what is better not known (Amendment A-108). Without these, people tell all.
    pub struct SecretRules in "rules.secrets" {
        /// How fond one must be of someone to keep quiet about what they did.
        keep_above,
        /// How fond, to tell them in confidence of what one did oneself.
        confide_above,
        /// How guilty one must feel to.
        guilt_above,
        /// How much it is to one of ordinary honour and ambition that what they did should not come out,
        /// beside being afraid (Amendment A-96).
        exposed,
        /// How much readier one is to tell what one was refused money for, in percent.
        spite_percent,
        /// How many days one keeps quiet for money.
        hush_days,
    }
}

kernel::world_rules! {
    /// What pride does (Amendment A-104). Without these, nothing.
    pub struct PrideRules in "rules.pride" {
        /// How much less being sorry weighs with the proudest, in percent.
        stubborn_percent,
        /// How much hungrier the proudest must be to ask for food, in percent of the way from where
        /// most ask to starving.
        ask_percent,
        /// How much gladder the proudest are to tell of the good they did, in percent.
        boast_percent,
    }
}

/// Decision systems, plugged into the kernel as the owner of goals, commitments, routines, and
/// traces (Appendix A, as amended by A-9).
pub struct MindsDomain {
    config: MindsConfig,
}

impl MindsDomain {
    /// Configure the minds.
    pub fn new(config: MindsConfig) -> Self {
        Self { config }
    }
}

impl Domain for MindsDomain {
    fn name(&self) -> &'static str {
        "minds"
    }

    fn owns(&self, fact_type: FactType) -> bool {
        schema::OWNED.contains(&fact_type)
    }

    fn cardinality(&self, fact_type: FactType) -> Cardinality {
        // A mind's motives and style are sets of dials; the trace's parts, a set of needs met
        // (Amendment A-51).
        if [
            schema::MOTIVE,
            schema::STYLE,
            schema::NATURE,
            schema::PARTS,
            schema::TOLD,
        ]
        .contains(&fact_type)
        {
            Cardinality::Many
        } else {
            Cardinality::One
        }
    }

    fn systems(&self) -> Vec<Box<dyn System>> {
        let c = self.config;
        let mut systems: Vec<Box<dyn System>> =
            vec![Box::new(think::Think::new(c.clock, c.day_seconds, c.rules))];
        // What minds say (Amendment A-61).
        if let Some(rules) = c.rules.speech {
            let hungry = c.rules.hungry_above;
            systems.push(Box::new(speech::Speech::new(
                c.clock,
                rules,
                c.rules.bidding,
                c.rules.quarrels,
                c.rules.schemes,
                speech::Bearing {
                    spirits: c.rules.spirits,
                    comfort: c.rules.comfort,
                    pride: c.rules.pride,
                    esteem: c.rules.esteem,
                    courting: c.rules.courting,
                    ambitions: c.rules.ambitions,
                    disgrace: c.rules.disgrace,
                    secrets: c.rules.secrets,
                    nature: c.rules.nature,
                    power: c.rules.power,
                },
                hungry,
            )));
        }
        // Each goes at the pace they can (Amendment A-116).
        systems.push(Box::new(gait::Gait));
        // And children take after their parents (Amendment A-118).
        systems.push(Box::new(nature::Nature));
        // What becomes of people by what they live through, and what they want (Amendments A-112,
        // A-113).
        if let Some(rules) = c.rules.character {
            systems.push(Box::new(character::Character::new(c.clock, rules)));
        }
        if let Some(rules) = c.rules.ambitions {
            systems.push(Box::new(ambition::Ambitions::new(c.clock, rules)));
        }
        // What heads of towns make of what is done in them (Amendment A-67).
        if let Some(rules) = c.rules.judging {
            systems.push(Box::new(judge::Judging::new(c.clock, rules)));
        }
        // How people stand to whoever heads their town (Amendment A-128).
        if let Some(rules) = c.rules.power {
            systems.push(Box::new(politics::Politics::new(
                c.clock,
                rules,
                c.governments,
            )));
        }
        if let Some(residents) = c.residents {
            systems.push(Box::new(seam::Seam::new(c.day_seconds as i64, residents)));
        }
        systems
    }

    fn compose(
        &self,
        fact_type: FactType,
        _current: Option<Value>,
        changes: &[Change],
    ) -> Result<Resolved, ResolveError> {
        // One mind, one decision at a time: a commitment is set or let go, never adjusted, and
        // two at once is a conflict. The same one come to twice over is one decision: whoever finds
        // nobody there, and has also arrived, lets go of the goal once (Amendment A-68).
        // What one agrees to as one does the last thing asked is a new promise, and stands
        // (Ruling 13, of duties).
        let promised: Vec<Change> = changes
            .iter()
            .copied()
            .filter(|c| fact_type == schema::DUTY && !matches!(c, Change::Tombstone))
            .collect();
        let changes = if promised.is_empty() {
            changes
        } else {
            &promised[..]
        };
        let changes = match changes {
            [first, rest @ ..] if rest.iter().all(|c| c == first) => std::slice::from_ref(first),
            _ => changes,
        };
        match changes {
            [Change::Set(v) | Change::Create(v)] => Ok(Resolved::Write(*v)),
            [Change::Tombstone] => Ok(Resolved::Tombstone),
            [_] => Err(ResolveError::new(
                "a commitment is set or let go, never adjusted",
            )),
            _ => Err(ResolveError::new("two competing decisions for one mind")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn domain() -> MindsDomain {
        MindsDomain::new(MindsConfig {
            clock: SimClock::new(1_000),
            day_seconds: 86_400,
            rules: MindRules {
                safety: None,
                judging: Some(judge::JudgeRules {
                    court_days: 7,
                    sure_above: 6000,
                    took: 10,
                    struck: 20,
                    broke: 15,
                    burned: 60,
                    killed: 200,
                    extorted: 30,
                    plotted: 60,
                    rose: 40,
                    again_percent: 25,
                    banish_above: 100,
                }),
                schemes: Some(SchemeRules {
                    demand_above: 40,
                    demand_days: 7,
                    yield_above: 1_500,
                    share_percent: 25,
                    make_good_above: 100,
                    make_good_points: 500,
                    slander_above: 3_000,
                    slander_days: 7,
                    plot_above: 2_000,
                    join_above: 3_000,
                    confide_above: 5_000,
                    plot_days: 30,
                }),
                exile: Some(ExileRules { leave_points: 900 }),
                returning: Some(ReturnRules {
                    return_points: 700,
                    vengeful_above: 60,
                }),
                watched: Some(WatchedRules { theft_percent: 200 }),
                guests: Some(GuestRules {
                    go_points: 350,
                    near_points: 500,
                    care_above: 200,
                }),
                power: Some(politics::PowerRules {
                    respect_percent: 50,
                    custom_per_day: 10,
                    custom_most: 2_000,
                    usurped: 1_500,
                    grudge_percent: 10,
                    ease_per_myriad: 100,
                    rise_above: 3_000,
                    stand_above: 4_500,
                    crowd: 2_000,
                    sworn: 3_000,
                    call_percent: 20,
                    call_above: 7_000,
                    shared: 500,
                    again_days: 60,
                    nerve: 120,
                    proud: 180,
                    weary_below: 35,
                    weary_days: 60,
                    grasping: 20,
                    set_in_ways: 10,
                    cow_days: 3,
                    favour_days: 14,
                    favour: 10,
                    hear_days: 7,
                    hold_points: 150,
                }),
                spirits: Some(SpiritRules {
                    listless_percent: 40,
                    temper_percent: 50,
                    willing: 1_000,
                }),
                mourning: Some(MourningRules {
                    mourn_above: 2_000,
                    mourn_points: 600,
                    vigil_seconds: 3_600,
                    still_percent: 40,
                }),
                comfort: Some(ComfortRules {
                    low_below: 1_500,
                    fond_above: 4_000,
                    go_points: 300,
                    say_points: 400,
                }),
                rearing: Some(RearingRules {
                    every_hours: 6,
                    go_points: 500,
                    fond_above: 7_000,
                }),
                nursing: Some(NursingRules {
                    ill_above: 2_000,
                    fond_above: 4_000,
                    go_points: 900,
                    again_hours: 6,
                    bed_percent: 150,
                    bed_most: 8_000,
                }),
                nature: Some(NatureRules {
                    yielding: 3_000,
                    cannot_say_no: 25,
                    forget_percent: 80,
                }),
                character: Some(CharacterRules {
                    cowed: 3,
                    embittered: 6,
                    guarded: 10,
                    hardened: 10,
                    bereaved: 5,
                    softened: 1,
                    near_above: 6_000,
                    most: 25,
                    habit: 1,
                    habit_times: 5,
                    mellow_days: 10,
                }),
                ambitions: Some(AmbitionRules {
                    driven_above: 60,
                    yearn_per_day: 50,
                    content_per_day: 100,
                    rest_days: 60,
                    give_up_days: 700,
                    riches_least: 100,
                    richer_times: 5,
                    leave_above: 2_500,
                    drive_percent: 50,
                    eager: 1_500,
                }),
                courting: Some(CourtingRules {
                    confess_above: 8_000,
                    timid: 20,
                    accept_above: 7_000,
                    again_days: 30,
                    propose_above: 8_500,
                    together_days: 20,
                    marry_above: 8_000,
                    endear_points: 80,
                    endear_days: 3,
                    stray_margin: 1_000,
                    leave_below: 3_000,
                }),
                esteem: Some(EsteemRules {
                    willing_percent: 30,
                    plot_percent: 50,
                    no_good: 2_000,
                }),
                disgrace: Some(DisgraceRules {
                    shy_percent: 80,
                    amends_percent: 50,
                    cornered: 20,
                }),
                secrets: Some(SecretRules {
                    keep_above: 6_000,
                    confide_above: 6_000,
                    guilt_above: 2_500,
                    exposed: 2_000,
                    spite_percent: 200,
                    hush_days: 30,
                }),
                pride: Some(PrideRules {
                    stubborn_percent: 80,
                    ask_percent: 60,
                    boast_percent: 200,
                }),
                posts: Some(PostRules {
                    post_points: 60,
                    poor_below: 50,
                    restless_above: 6000,
                    settle_days: 7,
                }),
                bidding: Some(BiddingRules {
                    bring_above: 1_500,
                    follow_above: 3_000,
                    strike_above: 7_000,
                    duty_points: 600,
                    lasts_seconds: 21_600,
                    kind_points: 300,
                }),
                regard: Some(RegardRules {
                    scruple_points: 200,
                    amends_above: 1_500,
                    confront_above: 1_500,
                    revenge_above: 6_000,
                    avenge_above: 7_000,
                }),
                quarrels: Some(QuarrelRules {
                    insult_above: 1_500,
                    threaten_above: 3_000,
                    plead_above: 4_000,
                }),
                speech: Some(SpeechRules {
                    gap_seconds: 300,
                    speak_above: 20,
                    greet_points: 20,
                    tale_points: 60,
                    tell_times: 4,
                    lonely_above: 3_000,
                    ask_points: 300,
                }),
                think_step_seconds: 5,
                cold_below_centi_c: 2_200,
                trust_half_age_seconds: 86_400,
                retry_seconds: 14_400,
                hop_cost: 20,
                walk_cost_per_hour: 200,
                routine_value: 300,
                switch_margin: 100,
                tired_above: 7_000,
                rested_below: 1_500,
                tired_margin: 200,
                need_above: 3_000,
                need_weight: 20,
                hungry_above: 4_000,
                work_value: 250,
                sleep_from_seconds: 22 * 3600,
                sleep_to_seconds: 6 * 3600,
                bare_hand_hardness: 1000,
                repair_value: 280,
                repair_below: 10_000,
                commitment_percent: 20,
                cold_cost_percent: 60,
                cold_harms_centi_c: 1_200,
                urgency_doubling: 1_500,
                urgency_points: 60,
                satiety_reserve: 4_000,
            },
            residents: Some(seam::ResidentMind {
                walk_speed_cm_s: 120,
                work_from_seconds: 8 * 3600,
                work_to_seconds: 17 * 3600,
                hours_spread_seconds: 2_700,
            }),
            governments: [[0; 3]; politics::GOVERNMENTS],
        })
    }

    #[test]
    fn minds_read_beliefs_and_their_own_commitments_never_reality() {
        // Ruling 14: every fact type a decision system reads is the information layer's or its
        // own. The kernel refuses any read a system did not declare, so this is the wall. The
        // seam is no decider: it makes a mind from the record a person crosses from, and reads
        // that record alone (Amendment A-24).
        for system in domain().systems() {
            if system.id().name() == "minds.seam" {
                for fact in system.reads() {
                    assert!(
                        fact.name().starts_with("society.resident."),
                        "the seam reads {}",
                        fact.name()
                    );
                }
                continue;
            }
            for fact in system.reads() {
                let name = fact.name();
                assert!(
                    name.starts_with("info.") || name.starts_with("mind."),
                    "{} reads {name}",
                    system.id().name()
                );
            }
        }
    }

    #[test]
    fn minds_write_only_their_commitments_and_intents() {
        let intents = [
            "physical.travel.to",
            "physical.travel.speed",
            "physical.travel.clear",
            "physical.act.open",
            "physical.act.take",
            "physical.act.consume",
            "physical.act.pick",
            "physical.act.pick_up_to",
            "physical.act.pick_of",
            "physical.act.work",
            "physical.act.drop",
            "physical.act.drop_into",
            "physical.act.strike",
            "economy.act.make",
            "economy.act.claim",
            "economy.act.pay",
            "economy.act.pay_much",
            "society.act.take_post",
            "society.act.judge",
            "society.act.rise",
            "society.act.side",
            "society.act.yield",
            "society.act.vote",
            "society.act.govern",
            "society.act.leave_town",
            "living.act.tend",
            "living.act.rest",
            "physical.act.dig",
            "physical.act.mend",
            "info.act.say",
            "info.act.say_to",
            "info.act.say_of",
            "info.act.say_as",
        ];
        for system in domain().systems() {
            for fact in system.writes() {
                let name = fact.name();
                assert!(
                    name.starts_with("mind.") || intents.contains(&name),
                    "{} writes {name}",
                    system.id().name()
                );
            }
        }
    }

    #[test]
    fn a_new_promise_stands_though_the_last_is_just_kept() {
        // Dave hands Erin what they asked for as he agrees to bring something more: the world ran on
        // for half a year before it met this, and stopped.
        let promise = Value::Vec3([1, 2, 5_000]);
        let compose = |fact, changes: &[Change]| domain().compose(fact, None, changes);
        for both in [
            [Change::Set(promise), Change::Tombstone],
            [Change::Tombstone, Change::Set(promise)],
        ] {
            assert_eq!(compose(schema::DUTY, &both), Ok(Resolved::Write(promise)));
            assert!(compose(schema::GOAL, &both).is_err(), "one goal at a time");
        }
        // The same thing decided twice is one decision.
        let twice = [Change::Tombstone, Change::Tombstone];
        assert_eq!(compose(schema::GOAL, &twice), Ok(Resolved::Tombstone));
    }
}
