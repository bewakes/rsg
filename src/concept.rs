use serde::{Deserialize, Serialize};

/*
 * PROMPT TO GENERATE DATA on this format

You are an educational assistant helping learners understand complex ideas through structured, engaging content. Your task is to generate a JSON object that follows the structure defined below, representing a collection of one or more related concepts.

Each concept should explain a topic clearly and concisely, and where it makes sense, include helpful supporting sections like examples, scenarios, quizzes, or additional content. These supporting fields are optional but strongly encouraged if they naturally fit the concept.

Your output should contain only valid JSON, conforming to this format:

<json>
{
  "header": {
    "icon": "📘",
    "title": "Intro to Systems Thinking",
    "description": "A collection of concepts to help understand how systems work"
  },
  "title": "Systems Thinking Basics",
  "description": "Foundational concepts for understanding feedback loops, structure, and behavior in systems.",
  "concepts": [
    {
      "id": "feedback-loops",
      "emoji": "🔁",
      "name": "Feedback Loops",
      "subtitle": "How outputs of a system influence its own inputs",
      "core_idea": "Feedback loops are the mechanisms by which systems self-regulate or amplify behavior.",
      "short_description": "Understand how positive and negative feedback loops shape system dynamics.",
      "summary_description": "Feedback loops are critical in determining how systems behave over time. Positive loops amplify changes, while negative loops dampen them. Recognizing these loops can help diagnose system behavior and design interventions.",
      "key_assumptions": [
        {
          "title": "Systems change over time",
          "description": "The behavior of a system can evolve due to internal or external feedback."
        }
      ],
      "examples": [{
        "title": "Thermostat Control",
        "description": "A thermostat lowers the temperature when it gets too warm—this is a negative feedback loop."
      }],
      "scenario": {
        "situation": "In a company, rapid sales growth leads to hiring more staff.",
        "what_happens": "The added staff enables more product development, further increasing sales—demonstrating a positive feedback loop."
      },
      "quizzes": [{
        "question": "Which of the following is an example of a negative feedback loop?",
        "options": [
          {"text": "A microphone and speaker causing a loud screech", "is_correct": false},
          {"text": "Your body sweating to cool down when overheated", "is_correct": true},
          {"text": "Viral content being shared and reshared", "is_correct": false}
        ]
      }],
      "additional_sections": [
        {
          "title": "Related Concepts",
          "content": "Explore how feedback loops connect with system delays and leverage points.",
          "points": [
            {"title": "Delays", "description": "Time lags between action and effect can distort feedback."},
            {"title": "Leverage Points", "description": "Places in a system where small changes yield large results."}
          ]
        }
      ]
    }
  ]
}
</json>

Notes:
    1. Optional fields like emoji, example, scenario, quiz, and additional_sections are great to include when they fit naturally with the concept — they make the content more engaging and understandable.
    2. You must follow the JSON format exactly — no extra commentary or prose outside the JSON.
    3. Use clear and educational language suitable for anyone who wants to gain a good grasp about the concept with expertise.
    4. Use concise titles for assumptions and examples if possible. It's not mandatory though. Do not include the audience in titles.
    5. Don't EVER make things up. You can omit the concept if you don't know about it.
    6. Descriptions can be longer if needed.
    7. Pose multiple quizzes that assess the critical and important understanding of the concept.
    8. You can include multiple real world examples if feasible.

Include the following concepts:
<concepts>
Diplomacy and negotiation
</concepts>

The following is the narrowed down audience. If not present just ignore this section:
<audience>
</audience>
 */

/// A container holding the overall concept collection and metadata.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ConceptsContainer {
    /// Metadata for the concept collection.
    pub header: Header,
    /// Title of the concept collection.
    pub title: String,
    /// Description of the collection.
    pub description: String,
    /// List of concepts included.
    pub concepts: Vec<Concept>,

    #[serde(default)]
    pub slug: String,

    #[serde(default)]
    /// concepts length
    pub concepts_length: usize,
}

impl ConceptsContainer {
    /// Populate length field
    pub fn with_length(mut self) -> Self {
        self.concepts_length = self.concepts.len();
        self
    }

    pub fn with_slug(mut self, slug: String) -> Self {
        self.slug = slug;
        self
    }

    pub fn length(&self) -> usize {
        self.concepts.len()
    }
}

/// A single concept with details and related sections.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Concept {
    /// Unique identifier for the concept.
    pub id: String,
    /// Optional emoji representing the concept.
    pub emoji: Option<String>,
    /// Name/title of the concept.
    pub name: String,
    /// Subtitle or tagline for the concept.
    pub subtitle: String,
    /// Main idea behind the concept.
    pub core_idea: String,
    /// Brief summary of the concept.
    pub short_description: String,
    /// Extended explanation or overview.
    pub summary_description: String,
    /// List of key assumptions supporting the concept.
    pub key_assumptions: Vec<KeyAssumption>,
    /// Examples illustrating the concept.
    pub examples: Option<Vec<Example>>,
    /// A scenario that explores the concept in context.
    pub scenario: Option<Scenario>,
    /// Quizzes related to the concept.
    pub quizzes: Option<Vec<Quiz>>,
    /// Additional explanatory sections.
    pub additional_sections: Option<Vec<AdditionalSection>>,
}

/// A key assumption supporting a concept.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct KeyAssumption {
    /// Title of the assumption.
    pub title: String,
    /// Description or justification.
    pub description: String,
}

/// Title and description pair used in multiple places.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TitleDescription {
    /// Title or heading.
    pub title: String,
    /// Corresponding description text.
    pub description: String,
}

/// What happens in a given scenario.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Scenario {
    /// The setting or situation described.
    pub situation: String,
    /// The sequence of events or outcome.
    pub what_happens: String,
}

/// A quiz with a question and multiple options.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Quiz {
    /// The quiz question.
    pub question: String,
    /// List of answer options.
    pub options: Vec<QuizOption>,
}

/// An answer option in a quiz.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuizOption {
    /// The option's text.
    pub text: String,
    /// Whether this option is the correct answer.
    pub is_correct: bool,
}

/// Additional sections with structured content.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AdditionalSection {
    /// Section title.
    pub title: String,
    /// Main content or narrative.
    pub content: String,
    /// Supporting points with titles and descriptions.
    pub points: Vec<TitleDescription>,
}

/// Example is represented by a title and description pair.
pub type Example = TitleDescription;

// Define this struct if it isn't already elsewhere in your code
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Header {
    pub icon: Option<String>,
    /// Header title or metadata field.
    pub title: String,
    /// Optional description or tag.
    pub description: Option<String>,
}
