//! The article word budget a review fix may spend.
//!
//! The guard is per article, not per beat: one round's replacement set is refused when the whole
//! rendered article ends below its series minimum and is shorter than before. The fixer sees one
//! beat at a time, so [`WordBudget::share`] divides what the article can lose over the round's
//! targets. Both sides use the same measurement, so a round that keeps to its shares cannot be
//! refused.

use crate::render::{Beat, Draft, Question, RenderContract, render};
use crate::review::ArticleSections;
use crate::vocabulary::Vocabulary;

/// The visible word count of the rendered article, with the renderer and normalisation the checker
/// judges `words.range` against. `None` when the article does not render.
pub fn rendered_word_count(
    sections: &ArticleSections,
    contract: &RenderContract,
    questions: &[Question],
) -> Option<u64> {
    let draft = Draft {
        beats: sections
            .order
            .iter()
            .map(|id| Beat {
                id: id.clone(),
                prose: sections.beats.get(id).cloned().unwrap_or_default(),
            })
            .collect(),
        questions: questions.to_vec(),
    };
    let html = render(contract, &draft).ok()?;
    let parsed = crate::parse_manifest(&html)?;
    Some(crate::visible_word_count(&parsed.body))
}

/// The current article word count against its series band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WordBudget {
    /// The rendered article's visible words.
    pub article_words: u64,
    /// The series minimum.
    pub min_words: u64,
    /// The series maximum.
    pub max_words: u64,
}

impl WordBudget {
    /// Measure the article. `None` when its series has no band or it does not render; the guard
    /// cannot judge such an article either.
    pub fn measure(
        sections: &ArticleSections,
        contract: &RenderContract,
        vocabulary: &Vocabulary,
        questions: &[Question],
    ) -> Option<Self> {
        let [min_words, max_words] = vocabulary.taxonomy.word_band(contract.series.trim())?;
        Some(Self {
            article_words: rendered_word_count(sections, contract, questions)?,
            min_words,
            max_words,
        })
    }

    /// Whether the guard refuses a fixed article of `after` words: below the minimum and shorter
    /// than before.
    pub fn refuses(&self, after: u64) -> bool {
        after < self.min_words && after < self.article_words
    }

    /// The most words the whole article may lose in one round; zero at or below the minimum.
    pub fn removable(&self) -> u64 {
        self.article_words.saturating_sub(self.min_words)
    }

    /// The words the target at `index` of `targets` may remove. The shares add up to exactly
    /// [`Self::removable`]; earlier targets take the remainder.
    pub fn share(&self, index: usize, targets: usize) -> u64 {
        let targets = (targets as u64).max(1);
        let extra = u64::from((index as u64) < self.removable() % targets);
        self.removable() / targets + extra
    }

    /// The budget line the fixer prompt carries for the target at `index` of `targets`.
    pub fn instruction(&self, index: usize, targets: usize) -> String {
        let share = self.share(index, targets);
        let limit = if share == 0 {
            "this replacement must not be shorter than the current beat text".to_owned()
        } else {
            format!(
                "this replacement may be at most {share} words shorter than the current beat text"
            )
        };
        format!(
            "the article has {} visible words and its series minimum is {}, so {} words may be \
             removed in this round across {targets} targeted beat(s); {limit}. Words are counted \
             on the rendered article: claim markers count as nothing and a citation marker counts \
             as its source id and locator",
            self.article_words,
            self.min_words,
            self.removable()
        )
    }
}
