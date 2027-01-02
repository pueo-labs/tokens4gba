//! What becomes of people: a word from Wren when somebody lands on time, second
//! best or late, or never gets there, and what they still say about it in open
//! water.
//!
//! A line may only claim what its column makes true. Where somebody was late or
//! left, it is not known which berth they saw last, or whether they ever came
//! aboard, so those lines say neither.

/// How a trip went.
pub const IN_TIME: u8 = 1;
/// In time, at another berth than the one on the card.
pub const NEAR: u8 = 2;
pub const TARDY: u8 = 3;
pub const LEFT: u8 = 4;
/// Her faces, as `g_face` has them.
pub const PLAIN: u8 = 1;
pub const WORRY: u8 = 4;
pub const SMILE: u8 = 5;
/// Added when they were not about their usual business.
pub const ODD: u8 = 8;

/// One person on one night, and what is said of them: in time, near, late and
/// left. Nobody lands near who will only land in one place.
pub struct Echo {
    pub night: usize,
    pub name: &'static str,
    /// Which of the trips under that name, counted from nought.
    pub trip: usize,
    pub words: [&'static str; 4],
    /// Her face as she says each of them: `s` smiles, `p` is plain, `w` worries.
    pub faces: &'static str,
    /// These words are all there is to say. No line about a berth goes before.
    pub whole: bool,
}

const fn of(
    night: usize,
    name: &'static str,
    faces: &'static str,
    words: [&'static str; 4],
) -> Echo {
    Echo {
        night,
        name,
        trip: 0,
        words,
        faces,
        whole: false,
    }
}

#[rustfmt::skip]
pub const ECHOES: &[Echo] = &[
    of(1, "Mrs Oake", "sppw", [
        "She has gone straight to see to her beans.",
        "The beans will have to manage until morning.",
        "She says beans do not mind. She does, a little.",
        "Mrs Oake never got home. I have sent word to the beans."]),
    of(1, "Nurse Pell", "ssww", [
        "Never yet late, and still not.",
        "She will run the rest. She is good at it.",
        "Her first time. She looked at the clock, not at me.",
        "Nurse Pell missed her shift. Somebody stayed on for her, and was kind about it."]),
    of(1, "Sam", "sspw", [
        "He waved at the whole platform. It waved back.",
        "There is a train from here too. He thinks so.",
        "The train had gone. He says he likes a bench.",
        "Sam never got his train. He said it was no trouble. It was some trouble."]),
    of(1, "a goat", "sspp", [
        "It looked back once. I think it likes us.",
        "It did not ask where it was. It ate the rope.",
        "It ate my timetable, so who can say.",
        "The goat never got to town. There is no garden left at the fort."]),

    of(2, "Old Brandt", "spww", [
        "He says you know your tides. High praise.",
        "He will wade home in the morning. He always has.",
        "He looked at the moon for a bit. Not at me.",
        "Old Brandt never got home. He says the marsh will still be there. It will."]),
    of(2, "Ida and child", "s-pw", [
        "The kettle was on. I could smell the tea.",
        "",
        "The child was asleep. The kettle was still on.",
        "Ida and the child never got to the marsh. Her mother let the kettle go cold."]),
    of(2, "Brother Anselm", "sspw", [
        "He blessed the boat and left me the flask.",
        "Any platform will do, he says, if you wait.",
        "The sleeper had gone. He still has the flask.",
        "Brother Anselm missed the sleeper. He has forgiven us twice, to be sure."]),
    of(2, "the reed cutter", "sspp", [
        "Most of his mud is on my deck now.",
        "He can sleep anywhere, he says. He showed me.",
        "He was asleep on his feet, and so was I.",
        "The reed cutter never got to bed. Mud to the knees, and now to the ears."]),

    of(3, "Dr Hale", "spww", [
        "She was asleep before I had the rope off.",
        "Not her own bed. She did not open her eyes to see.",
        "She will get four hours now. I had hoped for six.",
        "Dr Hale never got to bed. She is seeing people again already."]),
    of(3, "the Misses Lund", "sspp", [
        "They agree about something. It is the train.",
        "One says it is the wrong train. One says it is a better one.",
        "The train had gone. They agree whose fault it was.",
        "The Misses Lund missed their train. They are not speaking, except about us."]),
    of(3, "Pilot Roe", "sspw", [
        "Roe ran for the train, and made it. I saw.",
        "A slower train, says Roe, but a train.",
        "The train had gone. Roe says the next one is warmer.",
        "Pilot Roe never got that train. I owe Roe a coat, and an evening."]),
    of(3, "Nurse Pell", "s-pw", [
        "They were short of hands there. Not now.",
        "",
        "They had managed without her. Just.",
        "Nurse Pell never got back in. They managed. I wish they had not had to."]),
    of(3, "the night porter", "s-ww", [
        "First chair he has seen since noon.",
        "",
        "His supper is cold, and his feet are worse.",
        "The night porter never got home. On his feet since noon, and still on them."]),

    of(4, "Mr Finch", "s-ww", [
        "He told the nurse the one about the eel. She laughed.",
        "",
        "He had run out of jokes. That frightened me.",
        "Mr Finch saw no doctor tonight. He sends word that he is fine. I do not believe him."]),
    of(4, "the choir", "s-pw", [
        "They sang us off the platform. In tune, mostly.",
        "",
        "The train had gone. They sang anyway, a slow one.",
        "The choir never got their train. Nine voices, and not one cross word. I felt it."]),
    of(4, "Mrs Oake", "sppp", [
        "I heard her shout, and I heard the goat run.",
        "The goat has an hour's start. She has a stick.",
        "There are no cabbages now. There is a happy goat.",
        "Mrs Oake never caught the goat. I am told there were forty cabbages."]),
    of(4, "Dr Hale", "ppww", [
        "She was over the rail before I had tied up.",
        "They are bringing him round to her by cart.",
        "He had been lying there a while. He will mend.",
        "Dr Hale never got to that fall. A carpenter set the leg. It is nearly straight."]),

    of(5, "Keeper Ede", "p-pw", [
        "He did not wait for the rope.",
        "",
        "He said nothing. He was already climbing.",
        "Ede never got out there. He sat up with the spare lamp in his lap."]),
    of(5, "Nell", "s-pw", [
        "She says she could have walked it. There is sea.",
        "",
        "She says walking is faster. Tonight it might be.",
        "Nell never got home with us. I am told she walked. I do not ask how."]),
    of(5, "the telegram boy", "p-pw", [
        "He ran all the way up the steps with it.",
        "",
        "He ran all the same. One letter, for one hand.",
        "The telegram never came. I keep thinking whose hand it was for."]),
    of(5, "Mr Finch", "pwww", [
        "Straight in. Somebody took his hat for him.",
        "A doctor met him on the steps. No jokes at all.",
        "They took him in fast, and shut the door.",
        "Mr Finch got through the night, they say, and no thanks to us. I am going to visit."]),
    of(5, "Pilot Roe", "sspp", [
        "Soaked, proud and home. Roe bowed to the boat.",
        "Not home, but dry. Roe bowed anyway.",
        "Roe had dried out by then, and was less proud.",
        "Pilot Roe spent the night in wet boots. Still proud, I hear."]),

    of(6, "Mrs Lund", "ssww", [
        "I shut the engine down to listen. It is a girl, Dispatch.",
        "Not the bed they had ready. It is a girl, Dispatch.",
        "The baby did not wait. A girl. Both are well. My hands are not.",
        "Mrs Lund had her baby without a doctor, by a baker's lamp. A girl. Both are well. I should have been there."]),
    of(6, "Old Brandt", "spww", [
        "He brought one chair, and the cat. They are dry.",
        "He has a fire, and the cat. The sea has the rest.",
        "He had been sitting on the table. He did not say how long.",
        "The sea had the run of Old Brandt's house tonight, and I did not get him to a fire."]),
    of(6, "Dr Hale", "p-ww", [
        "Forty beds and one doctor. She rolled up her sleeves.",
        "",
        "They had put the worst ones by the door for her.",
        "Dr Hale never got across. The overflow beds had one nurse, and a long night."]),
    of(6, "Ida and child", "sspw", [
        "Two hundred and eleven gulls. I was told each one.",
        "Not their own door, but a warm one. Ninety gulls so far.",
        "The child fell asleep on my coat. I let them keep it.",
        "Ida and the child never got home. They are still counting gulls."]),

    of(7, "Dr Hale", "s-ww", [
        "I saw the lamps go on, one window after another.",
        "",
        "She went up the steps without a word.",
        "Dr Hale never got to the fever. The fort sat up with its own sick tonight."]),
    of(7, "Dr Amsel", "sspp", [
        "Amsel asked if this was the right pier. It was.",
        "Amsel asked if this was the right pier. Nearly.",
        "Amsel says it is a large harbor for its size.",
        "Dr Amsel never got to work. New in town, and now they have seen all of it."]),
    of(7, "the blood chest", "p-pw", [
        "They had the lid off before I let go.",
        "",
        "Still cold. That was the main thing, they said.",
        "The blood chest never got there. They managed with what they had. I do not like to ask."]),
    of(7, "Nell", "s-pw", [
        "She ate my sandwich on the way. I call that cured.",
        "",
        "The soup had gone cold. She says she had it standing up.",
        "Nell never got home to her supper. I found her some bread. It was not the same."]),
    Echo { trip: 1, ..of(7, "Dr Hale", "sppw", [
        "She thanked me. She never has the time.",
        "The wrong ward for the right doctor. She did not slow down.",
        "She fell asleep standing up. I nearly let her.",
        "Dr Hale never got to the east ward. They waited up for her."]) },

    of(8, "Keeper Ede", "s-pw", [
        "Seventy steps, in this wind, like a boy.",
        "",
        "Seventy steps in the dark. He knows them all.",
        "Ede never got out to his rock. He spent the night looking at where it was."]),
    of(8, "Mrs Oake", "s-pp", [
        "The goat went down the gangway first, like an admiral.",
        "",
        "The goat was seasick. So was I, a little.",
        "Mrs Oake never got off in the gale. I hear the goat was very calm about it."]),
    of(8, "Dr Amsel", "spww", [
        "Amsel knew the pier. I nearly cheered.",
        "The wrong pier, says Amsel, and ran. The right way.",
        "Two hurt, and a long wait. They will both mend.",
        "Dr Amsel never got to the two who were hurt. They will mend. They asked what kept us."]),
    of(8, "the Misses Lund", "s-pw", [
        "One cough, and two opinions about it.",
        "",
        "Two coughs now. They share everything in the end.",
        "The Misses Lund never saw a doctor. They coughed all night, in turns, like a clock."]),
    of(8, "Sam", "sspp", [
        "He is being useful. He is holding a door shut.",
        "Not where he asked. He is holding a door for somebody.",
        "He had gone to sleep standing up. I steered him off.",
        "Sam never got across. I am told he was useful where he was."]),
    Echo { whole: true, ..of(8, "your own supper", "sspp", [
        "Your supper is on your step, Dispatch, and still warm. Eat. I have the wheel.",
        "I have left your supper at \x11, still warm. Send somebody. Or go yourself. I have the wheel.",
        "Your supper is ashore at \x11, and cold. I put my cake in with it. Do not argue.",
        "I still owe you a supper, Dispatch. Come down to the boat when you go off, and we will share mine."]) },
];

/// What is remembered of the last trip, person by person in the order of the
/// people of open water: in time, near, late and left. The last row is for a
/// trip that was not their usual one.
#[rustfmt::skip]
pub const KNOWN: [[&str; 4]; 17] = [
    // Nurse Pell.
    ["She was on time last time. She says to thank you.",
     "We put her off at the other ward last time. She ran.",
     "Late for her shift last time. She has not mentioned it.",
     "We never got her there last time. She has brought a book."],
    // Dr Amsel.
    ["Calls us the one thing here that runs on time.",
     "The other ward, last time. Amsel has put it on the map.",
     "We were late last time. Amsel blames the map.",
     "We never got Amsel there last time. Wrong pier, says Amsel. It was us."],
    // Mr Finch.
    ["Got there last time, and feels better for it.",
     "The other ward, last time. New doctor, same jokes.",
     "Late last time. He has made a joke of it.",
     "We never got him there last time. He has known worse dates."],
    // Medicine.
    ["The last box got there in good time.",
     "The last box went to the other ward. They sent it on.",
     "The last box was late. Mind this one.",
     "The last box never got there. I think about that one."],
    // The choir.
    ["They sang our name on the platform last time.",
     "The other platform, last time. It had a better echo.",
     "Late last time. They sang the timetable at me.",
     "We never got them there last time. They have a song about it."],
    // Pilot Roe.
    ["Caught the train last time, thanks to you.",
     "We found Roe a slower train last time. But a train.",
     "Late last time. Roe says the train was later.",
     "We never got Roe to the train last time. No hard words. Some soft ones."],
    // Mail.
    ["The last bags caught the train.",
     "The last bags went the long way round. They got there.",
     "The last bags missed their train.",
     "The last bags never got there. One was for the mayor."],
    // A bride.
    ["She threw me the flowers last time. I caught them.",
     "The other platform, last time. He was on it. Luck.",
     "Late last time. Brides are, she says.",
     "We never got her there last time. She says she is used to waiting."],
    // Mrs Oake.
    ["The goat remembers you. It is nearly fond.",
     "She stayed with a friend last time. So did the goat.",
     "Late last time. The goat had eaten the supper.",
     "We never got her home last time. The goat was beside itself."],
    // Nell.
    ["Home in good time last time. She waves at the radio.",
     "She slept at a friend's last time. She taught them a song.",
     "Late last time. She says walking is faster.",
     "We never got her home last time. In the end she walked."],
    // Old Brandt.
    ["Says you know your tides. High praise.",
     "A strange hearth, last time. He rebuilt the fire.",
     "Late last time. He blames the moon.",
     "We never got him home last time. He blames the moon, and me."],
    // Two cousins.
    ["They have put you on the map. You are a small cloud.",
     "The wrong house last time, but a good supper.",
     "Late last time. Each blames the other's map.",
     "We never got them home last time. They call it an adventure."],
    // Eel boxes.
    ["The last boxes got there kicking.",
     "The last boxes went to the other crane. One got out.",
     "The last boxes were late, and cross.",
     "The last boxes never got there. I do not say so near these."],
    // Lamp oil.
    ["The last drums got there in good time.",
     "The last drums went to the other crane. They rolled them over.",
     "The last drums came late. Somebody lit candles.",
     "The last drums never got there. Somebody is sitting in the dark."],
    // Timber.
    ["The last planks are part of something now.",
     "The last planks went to the other crane. They floated them round.",
     "The last planks came late. The carpenter whittled a spoon.",
     "The last planks never got there. The yard wrote me a long letter."],
    // A piano.
    ["The last one got there, and in one key.",
     "The last one went to the other crane. They played it there.",
     "The last one was late. The concert began with clapping.",
     "The last one never got there. They hummed."],
    // Somebody on another errand than usual.
    ["Another errand last time, and in good time.",
     "Another errand last time, and near enough.",
     "Another errand last time, and we were late for it.",
     "Another errand last time, and it came to nothing. That was us."],
];

/// Which picture of her goes with each word of `ECHOES`, in the numbers the
/// cartridge keeps them by.
pub fn faces() -> impl Iterator<Item = u8> {
    ECHOES
        .iter()
        .flat_map(|e| e.faces.bytes())
        .map(|f| match f {
            b's' => SMILE,
            b'w' => WORRY,
            _ => PLAIN,
        })
}

/// The row of `ECHOES` for a trip, if it has one.
pub fn find(night: usize, name: &str, trip: usize) -> Option<u8> {
    ECHOES
        .iter()
        .position(|e| (e.night, e.name, e.trip) == (night, name, trip))
        .map(|i| i as u8)
}

/// All of these words, in the order the cartridge numbers them: memories first.
pub fn words() -> impl Iterator<Item = &'static str> {
    KNOWN
        .iter()
        .flatten()
        .chain(ECHOES.iter().flat_map(|e| &e.words))
        .copied()
}
