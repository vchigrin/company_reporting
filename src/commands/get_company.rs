use crate::model;
use crate::storage;
use crate::ui::markdown_screen::MarkdownScreen;
use clap::{ArgGroup, Args};
use eyre::Result;

#[derive(Debug, Args)]
#[command(group(ArgGroup::new("company").required(true).multiple(false).args(["inn", "name"])))]
pub struct GetCompanyArgs {
    #[arg(long)]
    pub inn: Option<String>,
    #[arg(long)]
    pub name: Option<String>,
}

pub fn process_get_company(db: &mut storage::Storage, args: &GetCompanyArgs) -> Result<()> {
    let company = match (&args.inn, &args.name) {
        (Some(inn), None) => db.get_company_by_inn(inn)?,
        (None, Some(name)) => db.get_company_by_name(name)?,
        _ => {
            panic!("Conflicting args passed");
        }
    };
    let markdown = build_markdown(&company)?;
    let mut screen = MarkdownScreen::new(markdown);
    screen.display()
}

fn build_markdown(company: &model::CompanyInfo) -> Result<String> {
    let mut result = String::new();
    result.push_str(&format!(
        "# Company: **{}** INN: **{}**\n",
        company.name, company.inn
    ));
    let mut periods: Vec<_> = company.raw_reports.keys().collect();
    periods.sort();
    result.push_str("## Known reports:\n");
    for period in periods {
        let report = &company.raw_reports[period];
        let has_balance = report.balance.is_some();
        let has_income = report.income.is_some();
        let has_cash_flow = report.cash_flow.is_some();
        result.push_str(&format!(
            " - **{}**; Has balance? {}; Has income report? {}; Has cash flow report? {}\n",
            period.short_string(),
            has_balance,
            has_income,
            has_cash_flow
        ));
    }
    result.push_str("## Known rating agency conclusions:\n");
    for conclusion in &company.ra_conclusions {
        let agency: &'static str = conclusion.rating_agency.into();
        let rating: &'static str = conclusion.rating.into();
        let forecast: &'static str = conclusion.forecast.into();
        result.push_str(&format!(
            " - **{}**; Agency: {}; Rating: {}; Forecast: {}\n",
            conclusion.date, agency, rating, forecast
        ));
    }
    result.push_str("## Notes:\n");
    for note in &company.notes {
        result.push_str(&format!("### {} {}:\n", note.id, note.date));
        result.push_str(&format!("{}\n\n", note.text));
    }
    result.push_str("# Related URLs:\n");
    for related_url in &company.related_urls {
        let url_kind: &'static str = related_url.url_kind.into();
        result.push_str(&format!(" - [{0}]({1})\n", url_kind, related_url.url));
    }
    Ok(result)
}
