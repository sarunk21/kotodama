# Illustration & Pictogram Systems: Rules a Solo Designer Can Use for ~150 Original Vocabulary Pictograms

Scope note: about 20 search/fetch calls. Several primary sources could not be read in full: design.duolingo.com now 301-redirects to the blog hub, the Dropbox Medium post returned 403, airbnb.design timed out, the Material product-icon and IBM pictogram pages came back empty, Springer is paywalled, and web.archive.org is blocked. Where only a search snippet was available, it is marked "(snippet)". Lines marked "Inference" are the researcher's own design reasoning, not sourced facts.

## 1. How did Duolingo, Drops, Headspace, Kurzgesagt, Material, Fluent, Dropbox, Airbnb and Shopify define their illustration/icon rules?

### Takeaway
The public, citable rules that hold up best are Duolingo's shape language (three rounded primitives, no sharp points, the fewest shapes that still make the object obvious), Microsoft/Fluent's app-icon rules (48×48 grid, 2px outer and 1px inner corner radius, straight-on view, at most two metaphors, few layers, 3-step colour ramps), and Material's keyline-shape grid. Drops, Headspace, Kurzgesagt, Dropbox and Airbnb publish no rulebook. For them, only their stated aims are documented: build a constrained system so the style scales, stay light, rely on white space.

### Cited Findings
**Duolingo**
- The illustration guide builds everything from three shapes: rounded rectangle, circle and rounded triangle. The rounded rectangle is the one used most. Pointy shapes are off-brand. Shapes may be cut apart as long as the edges stay rounded. Noses are made of 1–2 rounded rectangles. When a character bends, a new rounded rectangle is laid over the body instead of editing the existing shape. — [design.duolingo.com/illustration (snippet; page now redirects)](https://design.duolingo.com/illustration)
- The team adopted a minimalist style "that was fast to produce without sacrificing design quality and clarity". A small team was producing hundreds of illustrations and icons a year. — [Duolingo blog: Shape language](https://blog.duolingo.com/shape-language-duolingos-art-style/)
- Objects are drawn with "very few cleverly placed vector shapes", with enough space around them that the silhouette reads. The blog states the detail trade-off: too few details confuse learners, too many distract from the lesson. Art is framed with white negative space, and varied shape sizes create rhythm. — [Duolingo blog](https://blog.duolingo.com/shape-language-duolingos-art-style/)
- The style moved from hard-edged shapes on light grey (pre-2018) to brighter, rounder shapes on white, starting with Duolingo KIDS. Colour is "bold and bright", but the blog gives no palette values. — [Duolingo blog](https://blog.duolingo.com/shape-language-duolingos-art-style/)

**Microsoft Windows / Fluent app icons**
- Icons are aligned to a 48×48 grid. Outer corners use a 2px radius at 48×48 and inner corners a 1px radius. Use "as few shapes with as few corners as possible", and avoid extreme thick/thin contrast in the silhouette. — [Microsoft Learn: Windows app icon design](https://learn.microsoft.com/en-us/windows/apps/design/style/iconography/app-icon-design)
- Use literal metaphors and no more than two per icon (one is better). Add detail only to the most prominent layer. No text in icons. The page's test for a good icon is whether users can tell what it is without a label. — [Microsoft Learn](https://learn.microsoft.com/en-us/windows/apps/design/style/iconography/app-icon-design)
- Use a straight-on view. Perspective is an exception, e.g. showing a cylinder's top so it reads as having volume. Layers are flat and perpendicular to the viewer. Keep layers few and avoid extreme scale contrasts between shapes. — [Microsoft Learn](https://learn.microsoft.com/en-us/windows/apps/design/style/iconography/app-icon-design)
- Colour method: take three colours from one hue (light, mid, dark) and make three steps between each; most of the icon uses this "primary lane". Gradients, if any, run at 120° with light at the top-left, and only 1–2 steps. Do not rely on colour alone. Use dark, medium and light values so that at least half the icon passes 3:1 contrast on both light and dark themes. Yellow fails on light backgrounds and red is hard on dark ones. — [Microsoft Learn](https://learn.microsoft.com/en-us/windows/apps/design/style/iconography/app-icon-design)

**Google Material**
- Product icons use preset keyline shapes (circle, square, portrait rectangle, landscape rectangle, plus orthogonals and diagonals). These unify product icons and keep placement consistent. — [Material Design 1: Icons](https://m1.material.io/style/icons.html) (snippet via search)
- System icons use a 24×24 dp grid with a square keyline of 18 dp and a circle keyline of 20 dp diameter. — [Material: System icons](https://material.io/design/iconography/system-icons.html) (snippet)
- Exact product-icon keyline dimensions were not retrieved; see Gaps.

**Dropbox**
- The illustration lead's stated goal was to "scale illustration" and to "build a system with constraints so we could scale with consistency". — [Dropbox Design, Illustrating a more human brand pt. 2 (snippet; 403 on fetch)](https://medium.com/dropbox-design/illustrating-a-more-human-brand-part-2-d2e9494cc8a3)
- The official guidance lives in the Visual Imagery section of Dropbox Design Standards; its content was not read. — [Dropbox Design Standards](https://designstandards.dropbox.com/foundation/visual-imagery)

**Airbnb**
- In the redesign led by head of illustration Jennifer Hom, the style moved away from bubbly and childlike toward grounded, minimal and lightweight. Illustrations stay light because the design language relies on white space. Spot illustrations were made by scaling up the icon system, with at least three representations per concept. Airbnb released Tyrus, an open toolkit for freelance illustrators. — [Airbnb Design: Your Face Here (snippet; fetch timed out)](https://airbnb.design/your-face-here); [It's Nice That on Tyrus](https://www.itsnicethat.com/news/airbnb-tyrus-toolkit-illustration-261020)

**Drops**
- The app pairs every word with a custom illustration instead of an L1 translation. Its App Store listing says "custom illustrations for each vocabulary word makes it easy to remember". — [App Store listing](https://apps.apple.com/us/app/drops-kahoot-learn-a-language/id939540371)
- A third-party review describes orange or teal gradient backgrounds with mostly white elements on top, and says colour "is prominently used to denote different categories of learning". — [DesignRush](https://www.designrush.com/best-designs/apps/drops); [Desirability Lab review](https://desirabilitylab.com/posts/challenge-5-drops)

**Kurzgesagt**
- The studio's own process page mentions vector and pixel illustration combined with 2D flat animation and 3D. It publishes no style rulebook. Reviewers describe the look as flat, simple, with bold colour fields. — [Kurzgesagt video process](https://kurzgesagt.org/youtube/); [Arts at Michigan](https://artsatmichigan.umich.edu/ink/2019/09/27/simple-bright-beautiful-the-work-of-kurzgesagt)

**Atlassian** (substitute; it does publish illustration types)
- Atlassian separates spot illustrations (one concept, used for empty, error or success states) from low-fi UI and ambient patterns. Spots come in colourful (emphasis) and neutral (common tasks) variants. Its guidance: illustrate only when it supports the user's goal and the copy, because overuse raises cognitive load. — [Atlassian Design: Illustrations](https://atlassian.design/foundations/illustrations)

### Inferences
- For a flashcard pictogram set, the strongest transferable package combines two sources. From Duolingo: a primitive vocabulary of rounded rect, circle and rounded triangle, no sharp points, minimum shapes. From Fluent: a 48-unit grid, 2/1 outer/inner radius, front view, one metaphor, few layers, a 3-step tonal lane.
- Airbnb's "derive spots from the icon system" fits a solo designer well: define a pictogram as an icon with a fixed set of extra layers (fill, shadow, highlight), not as a separate illustration style.
- Flashcards differ from UI icons. The picture is the answer cue, not a control, so Duolingo's "few shapes, clear silhouette, white space" matters more than metaphor conventions.

### Gaps
- Headspace: no public illustration rules were found in this session (not searched in depth).
- Shopify Polaris "Creating icons" now redirects to shopify.dev and the content was not retrieved.
- Material product-icon keyline sizes, IBM pictogram rules and Dropbox's Visual Imagery rules were not retrieved (empty or blocked pages).
- Drops has no official style guide. Everything above comes from reviews and store copy.

## 2. What is a "signature" element in an icon family, and examples of it working?

### Takeaway
None of the sources read uses the term "signature element", so this section rests mostly on inference. The documented mechanisms for family consistency are shared constraints: a fixed primitive set and "no sharp corners" (Duolingo), shared keyline shapes (Material), a shared corner radius, light direction and shadow recipe (Fluent), and deriving everything from one icon system (Airbnb).

### Cited Findings
- Duolingo's always-rounded edges and three primitives act as a family-wide rule that makes any object look "Duolingo". — [design.duolingo.com (snippet)](https://design.duolingo.com/illustration)
- Fluent prescribes one light direction (top-left, gradient at 120°) and one shadow recipe defined at 48×48. The page warns that shadows become inconsistent across the system if that recipe is not followed. — [Microsoft Learn](https://learn.microsoft.com/en-us/windows/apps/design/style/iconography/app-icon-design)
- Material keyline shapes "unify" product icons. — [Material Design 1: Icons](https://m1.material.io/style/icons.html) (snippet)
- Mutual of Omaha's spot illustrations come in two sets, with and without a background circle, i.e. a shared frame device. — [Mutual of Omaha illustration guidelines (snippet)](https://design.mutualofomaha.com/brand-standards/illustrations)

### Inferences (design proposals, not sourced)
- Pick one signature device and apply it to every item. Candidates:
  1. A single highlight shape: the same rounded "glint" pill, always top-left at a fixed size (e.g. 2×6 units at 48), echoing Fluent's top-left light.
  2. An offset misregistration layer: a flat accent-colour copy of the silhouette shifted +2,+2 units behind the main shape. Cheap to produce, distinctive, and it survives at small sizes.
  3. A shared ground/badge: every object sits on the same soft rounded-square or circle tile (Material keyline circle at 40/48). This also normalises the visual weight of tall and wide objects.
- Choose only one or two. Stacking devices adds shapes, which works against Duolingo's minimal-shape principle.
- A highlight or misregistration layer can be a single SVG `<path>` with `fill="var(--pg-accent)"`, so it costs almost nothing per icon.

### Gaps
- No primary source was found that documents a named "signature element" for an app icon family with evidence that it improves recognition. The concept here is a design heuristic.

## 3. Colour: does colour-coding by semantic category help learners or distract?

### Takeaway
The evidence is mixed and depends on conditions. Colour coding helps visual search when there are few, highly discriminable colours mapped unambiguously to categories. It can be neutral or harmful when it is redundant or decorative, applied to simple visuals, or ambiguous. For flashcards, the colour of a category is also an extraneous cue: learners may come to rely on it and then fail when it is absent.

### Cited Findings
- Display research: colour coding for information location is most effective when many categories must be coded, the colours are highly discriminable in peripheral vision, and each category holds few objects. — [SWOV summary of Shontz et al.](https://swov.nl/en/publicatie/color-coding-information-location)
- How target-coloured items are distributed across a display affects search time (Carter 1979). — [Visual Search and Color Coding (abstract)](https://www.bohrium.com/paper-details/visual-search-and-color-coding/813116463853338625-48672)
- Learning research has found null or negative effects of colour coding in some studies. With low-detail visualisations, participants scored higher on retention without colour coding. — [Keller et al., eScholarship PDF (snippet)](https://escholarship.org/content/qt1wc6d7d1/qt1wc6d7d1.pdf?t=smvpju)
- Colour coding proved beneficial in relational category learning only when colours unambiguously and non-redundantly linked corresponding entities; otherwise it interfered. — [Lee et al. 2025, JEP:LMC](https://reasoninglab.psych.ucla.edu/wp-content/uploads/sites/273/2026/01/Lee_etal.JEP_LMC.2025.pdf)
- Colour coding helps most when the test also contains colour coding (an encoding/retrieval match). A meta-analysis of Dwyer's studies found a positive colour effect on vocabulary learning for university students but not for secondary students. — [Springer, Education and Information Technologies 2021 (snippet; paywalled)](https://link.springer.com/article/10.1007/s10639-021-10796-6)
- Fluent: do not rely on colour alone; combine it with shape and metaphor. — [Microsoft Learn](https://learn.microsoft.com/en-us/windows/apps/design/style/iconography/app-icon-design)
- Drops does colour-code categories, according to a reviewer. No efficacy data was found. — [DesignRush](https://www.designrush.com/best-designs/apps/drops)

### Inferences
- In drills, the learner should recall the word from the object, not from "green = food". Keep category colour on the chrome (tile background tint or a category badge in the browse list), where it helps navigation and search. Keep the object's own colours natural and limited.
- If category colours are used, keep them few (5–6 at most) and highly discriminable. Add a non-colour cue, such as the tile shape or a category glyph, to meet the "not colour alone" rule and support colour-blind users.
- Consider showing the pictogram in drills without the category tint (neutral tile). This prevents the colour from becoming a retrieval crutch, given the encoding/test-match finding.

### Gaps
- No study was found that tests category colour-coding specifically in picture-vocabulary flashcards. The Dwyer meta-analysis claim comes from a snippet of a paywalled article and was not checked against the original.

## 4. Practical SVG production: viewBox, small files, theming, and recognition testing

### Takeaway
Use a 48-unit grid (Fluent's base, which scales cleanly to 24 and 96), flat shapes with no strokes, and fills bound to a few CSS custom properties. Test with NN/g's out-of-context recognition method at the actual display size. Use ISO-style comprehension thresholds (≥67%, stricter 85%) as pass bars.

### Cited Findings
- Fluent designs at 48×48 and scales from there. The corner and shadow values are defined at 48. — [Microsoft Learn](https://learn.microsoft.com/en-us/windows/apps/design/style/iconography/app-icon-design)
- Material system icons use 24 dp with an 18 dp square and a 20 dp circle keyline, i.e. a live area of about 75–83% of the canvas. — [Material system icons (snippet)](https://material.io/design/iconography/system-icons.html)
- For theming, Fluent asks for values in the dark, medium and light ranges, ≥3:1 contrast for at least half of the icon on both themes, and optional separate light/dark assets. — [Microsoft Learn](https://learn.microsoft.com/en-us/windows/apps/design/style/iconography/app-icon-design)
- NN/g recognition test: show the icon alone with no label and ask what it is. Look for common phrases in the answers. If guesses miss, "ditch that icon idea and start over". Do not run label-to-icon matching as the recognition test. Later, test in context with time-to-locate and first-click metrics. Attractiveness can be rated 1–7, or by best/worst picks across the whole family. — [NN/g: Icon testing](https://www.nngroup.com/articles/icon-testing/)
- NN/g "5-second rule": if it takes more than 5 seconds to think of an icon for a concept, the icon probably won't communicate. Test memorability by asking the same users again a couple of weeks later. Keep icons simple and schematic, because detail blurs at small sizes. — [NN/g: Icon usability](https://www.nngroup.com/articles/icon-usability/)
- ISO 9186-1:2014 specifies a method for testing what proportion of people correctly comprehend a graphical symbol. — [ISO 9186-1 sample](https://cdn.standards.iteh.ai/samples/59226/10ccdf51569a4aeb87e0b42671a6c0e9/ISO-9186-1-2014.pdf)
- Acceptance thresholds: 67% comprehension under ISO 3864 and 85% under ANSI Z535.3-2022, as cited by a safety-sign study. An IIID protocol also cites 85%. — [PMC10258412](https://pmc.ncbi.nlm.nih.gov/articles/PMC10258412); [IIID Symbol Comprehension Testing Protocol](https://www.iiid.net/wp-content/uploads/Symbol-Comprehension-Testing-Protocol.pdf)

### Inferences (production rules for Kotodama, not sourced)
- **Canvas:** `viewBox="0 0 48 48"`. Live area is a 40×40 circle or 38×38 square keyline (2–4 units of padding). Tall objects use a 32×44 portrait rectangle and wide objects a 44×32 landscape one, following Material's keyline idea.
- **Coordinates:** snap to whole or half units and round path data to at most 1 decimal place. Run SVGO (or an equivalent) with no metadata and no IDs. A target of about 300–800 bytes per icon is plausible for 3–8 shapes.
- **Colour roles (4 tokens):** `--pg-ink` (outline-free dark details such as eyes, seams and handles), `--pg-base` (main body), `--pg-shade` (one flat shadow shape, the same hue darker), and `--pg-accent` (the signature device or category accent). Set them on `:root` and on a dark-theme selector. Inline SVG uses `fill="var(--pg-base)"`. SVGs loaded through `<img>` cannot read page CSS variables, so inline them or use `<use href>` sprites.
- **No strokes.** Use filled shapes only. Strokes scale non-uniformly and complicate the 2/1 radius rule. If an outline look is wanted, convert it to a filled outline path.
- **One flat shadow shape** per object, on the right/bottom side (light from the top-left, consistent with Fluent). Use no gradients.
- **QA loop per batch of about 20:** (a) overlay a keyline grid and check radii (2 outer, 1 inner at 48); (b) shrink all icons to the actual card size, e.g. 64px, and to 24px in a contact sheet, then squint-test the silhouettes; (c) run a family sheet comparison for odd ones out in weight, brightness or detail count; (d) show the pictograms with no labels to 5+ people (ideally Indonesian learners) and ask "what is this?". Redraw anything under 67% correct, aiming for 85%. (e) Retest a sample after about 2 weeks for memorability (NN/g).
- **Scaling to hundreds:** keep a living "parts library" of reusable primitives (handle, leg, leaf, wheel, window, face) built on the grid. Keep a detail budget (max shapes per icon, e.g. ≤8) and one signature device. Document each rule with a do/don't pair, as Duolingo does with noses and bends. Each new batch is reviewed against the full family sheet, not on its own. This applies Dropbox's "system with constraints so we could scale with consistency".
- **Ambiguous nouns:** for abstract or near-synonym N5 nouns (e.g. あさ/morning), use one metaphor (Fluent) plus a stable context prop, such as a sun at a fixed horizon height for time-of-day words. Follow Airbnb's practice of sketching at least three representations per concept before picking one.

### Gaps
- The exact pass criterion and procedure inside ISO 9186-1 (paywalled) were not verified. The 67%/85% figures come from a secondary source citing ISO 3864 and ANSI Z535.3.
- No authoritative source was found on SVG byte budgets or on CSS custom property theming specific to icon systems. Those rules are engineering inference.
