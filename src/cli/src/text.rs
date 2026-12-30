//! The results as text for people.

use std::fmt::Write;

use liftoff_adapters::liftoff_file::CalculationMode;
use liftoff_use_cases::calculation::{
    DesignResult, PerformanceResult, Problem, RodResult, SparResult,
};
use liftoff_use_cases::model_files::Note;

use crate::airfoils::Analysis;
use crate::models::{Calculation, Check};

pub const SPAR_NOTE: &str = "The spar and joiner values contain no safety margin.";

/// See question 25 in docs/help-review.md.
pub const V_TAIL_NOTE: &str = "The calculation of V-tails is not yet confirmed with real models.";

pub fn check(check: &Check) -> String {
    let mut lines = Vec::new();
    lines.extend(
        check
            .missing_airfoils
            .iter()
            .map(|name| missing_airfoil(name)),
    );
    lines.extend(check.unknown_fields.iter().map(|f| unknown_field(f)));
    lines.extend(check.notes.iter().map(note));
    for variant in &check.variants {
        for problem in [&variant.problem, &variant.spar_problem]
            .into_iter()
            .flatten()
        {
            lines.push(format!(
                "{}{}",
                prefix(&variant.name),
                problem_text(problem)
            ));
        }
    }
    let verdict = if check.is_ok { "OK" } else { "Not complete" };
    lines.insert(0, format!("{}: {verdict}", check.name));
    lines.join("\n") + "\n"
}

pub fn calculation(calculation: &Calculation) -> String {
    let mode = match calculation.calculation_mode {
        CalculationMode::Modern => "modern",
        CalculationMode::Classic => "classic",
    };
    let mut text = format!("{} (calculation mode: {mode})\n", calculation.name);
    for name in &calculation.missing_airfoils {
        text += &format!("{}\n", missing_airfoil(name));
    }
    for field in &calculation.unknown_fields {
        text += &format!("{}\n", unknown_field(field));
    }
    for variant in &calculation.variants {
        if !variant.name.is_empty() {
            text += &format!("\n== {} ==\n", variant.name);
        }
        text += &design(&variant.result);
    }
    text
}

pub fn analysis(analysis: &Analysis) -> String {
    let percent = |v: Option<f64>| v.map_or("-".to_owned(), |v| format!("{v:.1} %"));
    let mut text = String::new();
    let mut is_uncertain = false;
    for airfoil in &analysis.airfoils {
        let _ = writeln!(
            text,
            "{}: thickness {}, camber {}",
            airfoil.name,
            percent(airfoil.thickness_percent),
            percent(airfoil.camber_percent),
        );
        if airfoil.outline_unclear {
            text += "Check the outline\n";
        }
        text += "        Re   Highest CL   Lowest CD   at CL   Best L/D   at CL\n";
        for polar in &airfoil.polars {
            is_uncertain |= polar.is_uncertain;
            let mark = if polar.is_uncertain { " *" } else { "" };
            let points = (polar.highest_lift, polar.lowest_drag, polar.best_glide);
            let (Some(lift), Some(drag), Some(glide)) = points else {
                let _ = writeln!(text, "{:>10.0}   no useful result", polar.reynolds);
                continue;
            };
            let _ = writeln!(
                text,
                "{:>10.0}{:>13.2}{:>12.4}{:>8.2}{:>11.1}{:>8.2}{mark}",
                polar.reynolds,
                lift.lift_coefficient,
                drag.drag_coefficient,
                drag.lift_coefficient,
                glide.glide_ratio,
                glide.lift_coefficient,
            );
        }
        text.push('\n');
    }
    if is_uncertain {
        text += "* not reliable for this airfoil\n";
    }
    text + "Calculated with NeuralFoil, not measured\n"
}

fn design(result: &DesignResult) -> String {
    let mut rows = Vec::new();
    let mut add = |name: &str, value: Option<String>| {
        rows.extend(value.map(|value| format!("  {name:<28}{value}\n")));
    };
    let suggestions = &result.suggestions;
    let loading = suggestions.wing_loading_g_per_dm2;
    let margin = suggestions.static_margin_percent;
    let tail = suggestions.horizontal_tail.as_ref();
    add(
        "Suggested wing loading",
        loading.map(|v| format!("{v:.1} g/dm²")),
    );
    add(
        "Suggested static margin",
        margin.map(|v| format!("{v:.1} %")),
    );
    let tail_text = tail.and_then(|tail| {
        let tip = tail.sections.last()?;
        let (span, chord) = (2.0 * tip.position_mm, tip.chord_mm);
        let distance = tail.distance_from_wing_mm;
        Some(format!(
            "{span:.0} x {chord:.0} mm, {distance:.0} mm behind the wing root"
        ))
    });
    add("Suggested tail", tail_text);
    let v_tail = result.stability.as_ref().and_then(|s| s.v_tail.as_ref());
    add(
        "V-tail",
        v_tail.map(|tail| {
            format!(
                "{:.0}°, works as {:.2} dm² horizontal and {:.2} dm² vertical tail",
                tail.opening_angle_degrees, tail.horizontal_area_dm2, tail.vertical_area_dm2
            )
        }),
    );
    if let Some(overview) = &result.overview {
        add(
            "Flying weight",
            overview.mass_g.map(|v| format!("{v:.0} g")),
        );
        add("Wing area", Some(format!("{:.1} dm²", overview.area_dm2)));
        add(
            "Aspect ratio",
            Some(format!("{:.1}", overview.aspect_ratio)),
        );
        let best = overview.best_glide_ratio.as_ref();
        add(
            "Best glide ratio",
            best.map(|best| {
                let at_least = if best.is_uncertain { "at least " } else { "" };
                format!("{at_least}{:.1}", best.value)
            }),
        );
    }
    if let Some(stability) = &result.stability {
        let centers = &stability.centers_of_gravity_mm;
        add(
            "Center of gravity, safe",
            Some(format!("{:.1} mm", centers.safe)),
        );
        add(
            "Center of gravity, glide",
            Some(format!("{:.1} mm", centers.glide)),
        );
        add(
            "Center of gravity, speed",
            Some(format!("{:.1} mm", centers.speed)),
        );
        add(
            "Neutral point",
            Some(format!("{:.1} mm", stability.neutral_point_mm)),
        );
    }
    let mut text = rows.concat();
    if let Some(tail) = v_tail {
        text += &format!("  {V_TAIL_NOTE}\n");
        if tail.is_too_steep {
            text += "  The formulas are confirmed only from an opening angle of 100°\n";
        }
    }
    if let Some(problem) = &result.problem {
        text += &format!("  {}\n", problem_text(problem));
    }
    if let Some(performance) = &result.performance {
        text += &performance_table(performance);
    }
    match (&result.spar, &result.spar_problem) {
        (Some(spar), _) => text += &spar_table(spar),
        (None, Some(problem)) => text += &format!("\n  Spar: {}\n", problem_text(problem)),
        (None, None) => {}
    }
    text
}

fn performance_table(performance: &PerformanceResult) -> String {
    let mut text = "\n      CL   Speed m/s   Glide ratio   Sink m/s   Decalage °\n".to_owned();
    let mut is_uncertain = false;
    for point in &performance.points {
        is_uncertain |= point.is_uncertain;
        let mark = if point.is_uncertain { " *" } else { "" };
        let _ = writeln!(
            text,
            "  {:>6.2}{:>12.1}{:>14.1}{:>11.2}{:>13.1}{mark}",
            point.lift_coefficient,
            point.speed_m_per_s,
            point.glide_ratio,
            point.sink_rate_m_per_s,
            point.decalage_degrees,
        );
    }
    if is_uncertain {
        text += "  * outside the airfoil polars, so better than in reality\n";
    }
    text
}

fn spar_table(spar: &SparResult) -> String {
    let mut text = format!("\n  Spar for a lift of {:.0} N\n", spar.max_lift_n);
    text += "    Position mm   Cap mm   Web mm   Rovings   Joiner mm: carbon   glass   steel\n";
    for station in &spar.stations {
        let joiner = &station.wing_joiner;
        let _ = writeln!(
            text,
            "  {:>13.0}{:>9.2}{:>9.2}{:>10}{:>20}{:>8}{:>8}",
            station.position_mm,
            station.spar_cap_height_mm,
            station.shear_web_thickness_mm,
            station.roving_count,
            rod(&joiner.carbon),
            rod(&joiner.glass),
            rod(&joiner.steel),
        );
    }
    text + "  ! does not fit between the spar caps\n  " + SPAR_NOTE + "\n"
}

fn rod(rod: &RodResult) -> String {
    match rod.size_mm {
        Some(size) if rod.fits => format!("{size:.1}"),
        Some(size) => format!("{size:.1}!"),
        None => "-".to_owned(),
    }
}

fn prefix(variant: &str) -> String {
    if variant.is_empty() {
        String::new()
    } else {
        format!("{variant}: ")
    }
}

fn missing_airfoil(name: &str) -> String {
    format!("Nobody has the airfoil \"{name}\". Name its folder with --airfoils.")
}

fn unknown_field(path: &str) -> String {
    format!("Liftoff does not know the field {path}")
}

pub fn note(note: &Note) -> String {
    match note {
        Note::VariantSkipped { variant } => {
            format!("The variant \"{variant}\" has no complete wing and was left out")
        }
        Note::PanelBreakConflict { variant } => {
            format!(
                "{}The old file has two different panel breaks",
                prefix(variant)
            )
        }
        Note::PanelBreakWithoutSweep { variant } => {
            format!("{}The panel break has no sweep offset", prefix(variant))
        }
        Note::PanelBreakSkipped { variant } => {
            format!("{}An incomplete panel break was left out", prefix(variant))
        }
        Note::PanelBreakOutOfOrder { variant } => {
            format!(
                "{}A panel break is not between its neighbors",
                prefix(variant)
            )
        }
        Note::TailSkipped { variant } => {
            format!(
                "{}An incomplete horizontal tail was left out",
                prefix(variant)
            )
        }
        Note::AirfoilUnclear { airfoil } => format!("Check the outline of the airfoil {airfoil}"),
    }
}

fn problem_text(problem: &Problem) -> String {
    match problem {
        Problem::AspectRatioTooLow => "The aspect ratio is too low for the formulas",
        Problem::TailTooClose => "The horizontal tail is too close to the wing",
        Problem::UnknownAirfoil => "An airfoil is missing or has no usable polars",
        Problem::MissingAirfoil => "The wing has no airfoil",
        Problem::MissingWingLoading => "The wing loading or the mass without wing is missing",
        Problem::MissingLiftCoefficient => "The lift coefficient is missing",
        Problem::MissingStaticMargin => "The static margin is missing",
        Problem::MissingHorizontalTail => "The horizontal tail is missing",
        Problem::MissingAirfoilThickness => "The airfoil thickness is missing",
        Problem::MissingSparWidth => "The spar width is missing",
        Problem::SparTooWeak { position_mm } => {
            return format!("The spar is too weak at {position_mm:.0} mm");
        }
        Problem::Other => "This cannot be calculated. Check the shape and the airfoils",
    }
    .to_owned()
}
