//! Deterministic prospective-memory trigger patterns and evaluation.

use chrono::{DateTime, Datelike, Duration, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TriggerPattern {
    /// The input equals this string byte for byte.
    Exact(String),
    /// Kept so stored values still deserialize. It used to fire on a
    /// case-insensitive substring; it now fires on nothing. Use [`Self::Exact`].
    Contains(String),
    /// Kept so stored values still deserialize. It was never a regex (it ran
    /// a substring scan); it now fires on nothing. Use [`Self::Exact`].
    Regex(String),
    /// Matches any of the given patterns
    AnyOf(Vec<TriggerPattern>),
    /// Matches all of the given patterns
    AllOf(Vec<TriggerPattern>),
}

impl TriggerPattern {
    /// Whether `input` is exactly the declared key.
    ///
    /// `Exact` compares bytes. `Contains` and `Regex` never match: they
    /// described a text scan, which is not a deterministic handle.
    pub fn matches(&self, input: &str) -> bool {
        match self {
            Self::Exact(s) => input == s,
            Self::Contains(_) | Self::Regex(_) => false,
            Self::AnyOf(patterns) => patterns.iter().any(|p| p.matches(input)),
            Self::AllOf(patterns) => patterns.iter().all(|p| p.matches(input)),
        }
    }

    /// Whether this pattern can fire at all: it holds no `Contains` or `Regex`
    /// leaf that would have to match (`AnyOf` needs one evaluable branch,
    /// `AllOf` needs every branch evaluable).
    pub fn can_fire(&self) -> bool {
        match self {
            Self::Exact(_) => true,
            Self::Contains(_) | Self::Regex(_) => false,
            Self::AnyOf(patterns) => patterns.iter().any(Self::can_fire),
            Self::AllOf(patterns) => patterns.iter().all(Self::can_fire),
        }
    }

    /// Create a pattern in the retired substring form. It never fires; see
    /// [`Self::Contains`].
    pub fn contains(s: impl Into<String>) -> Self {
        Self::Contains(s.into())
    }

    /// Create an exact match pattern
    pub fn exact(s: impl Into<String>) -> Self {
        Self::Exact(s.into())
    }
}

/// Pattern for matching context.
///
/// Every arm is exact, case-sensitive equality between the stored value and a
/// handle the caller declared in the context. Nothing is matched by substring.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ContextPattern {
    /// The declared codebase name equals this name.
    InCodebase(String),
    /// A declared active file path equals this path. The variant keeps its
    /// stored name; it is not a glob and not a substring.
    FilePattern(String),
    /// A declared active topic or tag equals this value.
    TopicActive(String),
    /// The declared user mode equals this value.
    UserMode(String),
    /// Multiple conditions
    Composite {
        /// All conditions that must match
        all: Vec<ContextPattern>,
        /// Any conditions (at least one must match)
        any: Vec<ContextPattern>,
    },
}

impl ContextPattern {
    /// Check if context matches this pattern
    pub fn matches(&self, context: &Context) -> bool {
        match self {
            Self::InCodebase(name) => context.project_name.as_deref() == Some(name.as_str()),
            Self::FilePattern(path) => context.active_files.iter().any(|file| file == path),
            Self::TopicActive(topic) => context.active_topics.iter().any(|active| active == topic),
            Self::UserMode(mode) => context.user_mode.as_deref() == Some(mode.as_str()),
            Self::Composite { all, any } => {
                let all_match = all.is_empty() || all.iter().all(|p| p.matches(context));
                let any_match = any.is_empty() || any.iter().any(|p| p.matches(context));
                all_match && any_match
            }
        }
    }

    /// Create a codebase pattern
    pub fn in_codebase(name: impl Into<String>) -> Self {
        Self::InCodebase(name.into())
    }

    /// Create a file pattern
    pub fn file_pattern(pattern: impl Into<String>) -> Self {
        Self::FilePattern(pattern.into())
    }

    /// Create a topic pattern
    pub fn topic_active(topic: impl Into<String>) -> Self {
        Self::TopicActive(topic.into())
    }
}

/// Trigger types for intentions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IntentionTrigger {
    /// Trigger at a specific time
    TimeBased {
        /// The time to trigger
        at: DateTime<Utc>,
    },

    /// Trigger after a duration from creation
    DurationBased {
        /// Duration to wait before triggering
        after: Duration,
        /// Calculated trigger time (set on creation)
        trigger_at: Option<DateTime<Utc>>,
    },

    /// Trigger based on an event/condition
    EventBased {
        /// Description of the condition
        condition: String,
        /// Pattern to match
        pattern: TriggerPattern,
    },

    /// Trigger based on context
    ContextBased {
        /// Context pattern to match
        context_match: ContextPattern,
    },

    /// Trigger when an activity is completed
    ActivityBased {
        /// Activity that must complete
        activity: String,
        /// Pattern to match completion
        completion_pattern: TriggerPattern,
    },

    /// Recurring trigger (repeats)
    Recurring {
        /// Base trigger type
        base: Box<IntentionTrigger>,
        /// Recurrence pattern
        recurrence: RecurrencePattern,
        /// Next occurrence
        next_occurrence: Option<DateTime<Utc>>,
    },

    /// Compound trigger (multiple conditions)
    Compound {
        /// All triggers that must fire
        all_of: Vec<IntentionTrigger>,
        /// Any triggers (at least one must fire)
        any_of: Vec<IntentionTrigger>,
    },
}

impl IntentionTrigger {
    /// Create a time-based trigger
    pub fn at_time(time: DateTime<Utc>) -> Self {
        Self::TimeBased { at: time }
    }

    /// Create a duration-based trigger
    pub fn after_duration(duration: Duration) -> Self {
        Self::DurationBased {
            after: duration,
            trigger_at: Some(Utc::now() + duration),
        }
    }

    /// Create an event-based trigger
    pub fn on_event(condition: impl Into<String>, pattern: TriggerPattern) -> Self {
        Self::EventBased {
            condition: condition.into(),
            pattern,
        }
    }

    /// Create a context-based trigger
    pub fn on_context(context_match: ContextPattern) -> Self {
        Self::ContextBased { context_match }
    }

    /// Check if this trigger matches the current state
    pub fn is_triggered(&self, context: &Context, events: &[String]) -> bool {
        self.is_triggered_at(context, events, context.timestamp)
    }

    /// Check if this trigger matches at an explicitly supplied time.
    ///
    /// Keeping time injectable makes trigger checks deterministic and lets the
    /// MCP layer evaluate stored intentions against its public `current_time`
    /// check context without consulting the wall clock again.
    pub fn is_triggered_at(
        &self,
        context: &Context,
        events: &[String],
        now: DateTime<Utc>,
    ) -> bool {
        match self {
            Self::TimeBased { at } => now >= *at,
            Self::DurationBased { trigger_at, .. } => trigger_at.is_some_and(|t| now >= t),
            Self::EventBased { pattern, .. } => events.iter().any(|e| pattern.matches(e)),
            Self::ContextBased { context_match } => context_match.matches(context),
            Self::ActivityBased {
                completion_pattern, ..
            } => events.iter().any(|e| completion_pattern.matches(e)),
            Self::Recurring {
                base,
                next_occurrence,
                ..
            } => {
                next_occurrence.is_some_and(|t| now >= t)
                    && base.is_triggered_at(context, events, now)
            }
            Self::Compound { all_of, any_of } => {
                if all_of.is_empty() && any_of.is_empty() {
                    return false;
                }
                let all_match = all_of.is_empty()
                    || all_of
                        .iter()
                        .all(|t| t.is_triggered_at(context, events, now));
                let any_match = any_of.is_empty()
                    || any_of
                        .iter()
                        .any(|t| t.is_triggered_at(context, events, now));
                all_match && any_match
            }
        }
    }

    /// Whether this trigger contains a recurring schedule at any depth.
    pub fn contains_recurrence(&self) -> bool {
        match self {
            Self::Recurring { .. } => true,
            Self::Compound { all_of, any_of } => all_of
                .iter()
                .chain(any_of.iter())
                .any(Self::contains_recurrence),
            _ => false,
        }
    }

    /// Advance a recurring trigger to its next occurrence after it fires, so it
    /// re-arms instead of staying perpetually triggered. Returns true if the
    /// trigger is recurring and was advanced (the intention should return to
    /// Active), false for one-shot triggers (which stay fulfilled/triggered).
    /// Recurs into Compound so a recurring sub-trigger inside a compound re-arms.
    pub fn re_arm(&mut self, now: DateTime<Utc>) -> bool {
        match self {
            Self::Recurring {
                recurrence,
                next_occurrence,
                ..
            } => {
                let Some(mut next) = *next_occurrence else {
                    let candidate = recurrence.next_occurrence(now);
                    if candidate <= now {
                        return false;
                    }
                    *next_occurrence = Some(candidate);
                    return true;
                };

                if next > now {
                    return false;
                }

                // Fixed absolute intervals can catch up in constant time. A
                // user may supply an old RFC3339 anchor with a one-minute
                // cadence; iterating once per missed slot would make `check`
                // unbounded even though trigger depth and count are bounded.
                let fixed_seconds = match recurrence {
                    RecurrencePattern::EveryMinutes(minutes) => {
                        minutes.checked_mul(60).filter(|value| *value > 0)
                    }
                    RecurrencePattern::EveryHours(hours) => {
                        hours.checked_mul(3_600).filter(|value| *value > 0)
                    }
                    RecurrencePattern::Custom { interval } => {
                        let seconds = interval.num_seconds();
                        (seconds > 0).then_some(seconds)
                    }
                    _ => None,
                };
                if let Some(interval_seconds) = fixed_seconds {
                    let elapsed_seconds = (now - next).num_seconds();
                    let steps = elapsed_seconds / interval_seconds + 1;
                    let advance_seconds = interval_seconds.checked_mul(steps);
                    let candidate = advance_seconds
                        .and_then(Duration::try_seconds)
                        .and_then(|advance| next.checked_add_signed(advance));
                    let Some(candidate) = candidate else {
                        return false;
                    };
                    *next_occurrence = Some(candidate);
                    return true;
                }

                // Preserve the cadence anchored by the previous occurrence,
                // while skipping missed slots. The strict progress check keeps
                // invalid zero/negative custom intervals from looping forever.
                for _ in 0..4_096 {
                    if next > now {
                        *next_occurrence = Some(next);
                        return true;
                    }
                    let candidate = recurrence.next_occurrence(next);
                    if candidate <= next {
                        return false;
                    }
                    next = candidate;
                }
                // Calendar schedules older than the bounded catch-up horizon
                // resume after `now`; this preserves safety without inventing
                // a local timezone (all core timestamps are UTC).
                let candidate = recurrence.next_occurrence(now);
                if candidate <= now {
                    return false;
                }
                *next_occurrence = Some(candidate);
                true
            }
            Self::Compound { all_of, any_of } => {
                let mut any = false;
                for t in all_of.iter_mut().chain(any_of.iter_mut()) {
                    any |= t.re_arm(now);
                }
                any
            }
            _ => false,
        }
    }

    /// Re-arm only recurring branches that actually matched this check.
    /// This matters for `any_of`: a due but context-mismatched sibling must keep
    /// its occurrence instead of being consumed when another branch fires.
    pub fn re_arm_triggered(
        &mut self,
        context: &Context,
        events: &[String],
        now: DateTime<Utc>,
    ) -> bool {
        // A matching descendant of a false compound did not contribute to
        // this occurrence and must not be consumed by a matching sibling.
        if !self.is_triggered_at(context, events, now) {
            return false;
        }
        match self {
            Self::Recurring { base, .. } => {
                let base_rearmed = base.re_arm_triggered(context, events, now);
                self.re_arm(now) || base_rearmed
            }
            Self::Compound { all_of, any_of } => {
                let mut rearmed = false;
                for trigger in all_of.iter_mut().chain(any_of.iter_mut()) {
                    rearmed |= trigger.re_arm_triggered(context, events, now);
                }
                rearmed
            }
            _ => false,
        }
    }

    /// Get a human-readable description of the trigger
    pub fn description(&self) -> String {
        match self {
            Self::TimeBased { at } => format!("At {}", at.format("%Y-%m-%d %H:%M")),
            Self::DurationBased { after, .. } => {
                let hours = after.num_hours();
                let minutes = after.num_minutes() % 60;
                if hours > 0 {
                    format!("In {hours} hours {minutes} minutes")
                } else {
                    format!("In {minutes} minutes")
                }
            }
            Self::EventBased { condition, .. } => format!("When: {condition}"),
            Self::ContextBased { context_match } => match context_match {
                ContextPattern::InCodebase(name) => format!("In {name} codebase"),
                ContextPattern::FilePattern(pattern) => format!("Working on {pattern}"),
                ContextPattern::TopicActive(topic) => format!("Discussing {topic}"),
                ContextPattern::UserMode(mode) => format!("In {mode} mode"),
                ContextPattern::Composite { .. } => "Complex context".to_string(),
            },
            Self::ActivityBased { activity, .. } => format!("After completing: {activity}"),
            Self::Recurring {
                base, recurrence, ..
            } => {
                format!("{} ({})", base.description(), recurrence.description())
            }
            Self::Compound { all_of, any_of } => {
                let parts: Vec<String> = all_of
                    .iter()
                    .chain(any_of.iter())
                    .map(IntentionTrigger::description)
                    .collect();
                parts.join(" and ")
            }
        }
    }
}

/// Recurrence patterns for recurring intentions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RecurrencePattern {
    /// Every N minutes
    EveryMinutes(i64),
    /// Every N hours
    EveryHours(i64),
    /// Daily at specific time
    Daily { hour: u32, minute: u32 },
    /// Weekly on specific days
    Weekly {
        days: Vec<chrono::Weekday>,
        hour: u32,
        minute: u32,
    },
    /// Monthly on specific day
    Monthly { day: u32, hour: u32, minute: u32 },
    /// Custom interval
    Custom { interval: Duration },
}

impl RecurrencePattern {
    /// Get the next occurrence from a given time
    pub fn next_occurrence(&self, from: DateTime<Utc>) -> DateTime<Utc> {
        match self {
            Self::EveryMinutes(mins) => from + Duration::minutes(*mins),
            Self::EveryHours(hours) => from + Duration::hours(*hours),
            Self::Daily { hour, minute } => {
                let today = from.date_naive();
                // Default to midnight if invalid time (00:00:00 is always valid)
                let time = chrono::NaiveTime::from_hms_opt(*hour, *minute, 0)
                    .unwrap_or(chrono::NaiveTime::MIN);
                let datetime = today.and_time(time);
                let result = DateTime::<Utc>::from_naive_utc_and_offset(datetime, Utc);

                if result <= from {
                    result + Duration::days(1)
                } else {
                    result
                }
            }
            Self::Weekly { days, hour, minute } => {
                // Find next matching day
                let mut candidate = from + Duration::days(1);
                for _ in 0..7 {
                    if days.contains(&candidate.weekday()) {
                        let date = candidate.date_naive();
                        // Default to midnight if invalid time
                        let time = chrono::NaiveTime::from_hms_opt(*hour, *minute, 0)
                            .unwrap_or(chrono::NaiveTime::MIN);
                        return DateTime::<Utc>::from_naive_utc_and_offset(
                            date.and_time(time),
                            Utc,
                        );
                    }
                    candidate += Duration::days(1);
                }
                from + Duration::days(7) // Fallback
            }
            Self::Monthly { day, hour, minute } => {
                let current_month = from.month();
                let current_year = from.year();

                let target_date = chrono::NaiveDate::from_ymd_opt(
                    current_year,
                    current_month,
                    (*day).min(28), // Safe day
                )
                .unwrap_or_else(|| from.date_naive());

                // Default to midnight if invalid time
                let time = chrono::NaiveTime::from_hms_opt(*hour, *minute, 0)
                    .unwrap_or(chrono::NaiveTime::MIN);

                let result =
                    DateTime::<Utc>::from_naive_utc_and_offset(target_date.and_time(time), Utc);

                if result <= from {
                    // Go to next month
                    let next_month = if current_month == 12 {
                        1
                    } else {
                        current_month + 1
                    };
                    let next_year = if current_month == 12 {
                        current_year + 1
                    } else {
                        current_year
                    };

                    let next_date =
                        chrono::NaiveDate::from_ymd_opt(next_year, next_month, (*day).min(28))
                            .unwrap_or_else(|| from.date_naive());

                    DateTime::<Utc>::from_naive_utc_and_offset(next_date.and_time(time), Utc)
                } else {
                    result
                }
            }
            Self::Custom { interval } => from + *interval,
        }
    }

    /// Get a human-readable description
    pub fn description(&self) -> String {
        match self {
            Self::EveryMinutes(mins) => format!("every {mins} minutes"),
            Self::EveryHours(hours) => format!("every {hours} hours"),
            Self::Daily { hour, minute } => format!("daily at {hour:02}:{minute:02}"),
            Self::Weekly { days, hour, minute } => {
                let day_names: Vec<_> = days.iter().map(|d| format!("{d:?}")).collect();
                format!("every {} at {hour:02}:{minute:02}", day_names.join(", "))
            }
            Self::Monthly { day, hour, minute } => {
                format!("monthly on day {day} at {hour:02}:{minute:02}")
            }
            Self::Custom { interval } => format!("every {} minutes", interval.num_minutes()),
        }
    }
}

/// A future intention to be remembered
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Context {
    /// Current time
    pub timestamp: DateTime<Utc>,
    /// Current project name
    pub project_name: Option<String>,
    /// Current project path
    pub project_path: Option<String>,
    /// Active files being worked on
    pub active_files: Vec<String>,
    /// Active topics/tags
    pub active_topics: Vec<String>,
    /// Current user mode (debugging, reviewing, etc.)
    pub user_mode: Option<String>,
    /// Recent events (for event-based triggers)
    pub recent_events: Vec<String>,
    /// People/entities mentioned recently
    pub mentioned_entities: Vec<String>,
    /// Current conversation context
    pub conversation_context: Option<String>,
}

impl Default for Context {
    fn default() -> Self {
        Self {
            timestamp: Utc::now(),
            project_name: None,
            project_path: None,
            active_files: Vec::new(),
            active_topics: Vec::new(),
            user_mode: None,
            recent_events: Vec::new(),
            mentioned_entities: Vec::new(),
            conversation_context: None,
        }
    }
}

impl Context {
    /// Create a new context
    pub fn new() -> Self {
        Self::default()
    }

    /// Set project
    pub fn with_project(mut self, name: impl Into<String>, path: impl Into<String>) -> Self {
        self.project_name = Some(name.into());
        self.project_path = Some(path.into());
        self
    }

    /// Add active file
    pub fn with_file(mut self, file: impl Into<String>) -> Self {
        self.active_files.push(file.into());
        self
    }

    /// Add topic
    pub fn with_topic(mut self, topic: impl Into<String>) -> Self {
        self.active_topics.push(topic.into());
        self
    }

    /// Set user mode
    pub fn with_mode(mut self, mode: impl Into<String>) -> Self {
        self.user_mode = Some(mode.into());
        self
    }

    /// Add event
    pub fn with_event(mut self, event: impl Into<String>) -> Self {
        self.recent_events.push(event.into());
        self
    }

    /// Add mentioned entity
    pub fn with_entity(mut self, entity: impl Into<String>) -> Self {
        self.mentioned_entities.push(entity.into());
        self
    }
}
