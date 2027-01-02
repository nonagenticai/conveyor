#![forbid(unsafe_code)]
//! `capabilities.portfolio` — the capability catalogue as the planning and reporting unit
//! (conveyor#3147 C-U1).
//!
//! A pure read: active catalogue capabilities (`meta.catalogue_id='business'`) aggregated by
//! C-ID over the existing project, contract, benefit, evidence and trace-link rows, with
//! unlinked rows reported as unlinked rather than attached speculatively.

use sqlx::PgConnection;

use conveyor_domain::capability::assessment::{Criterion, Kpi, Measured};
use conveyor_store as store;

use crate::capability::{
    CapabilityPortfolioIn, CapabilityPortfolioOut, PortfolioBenefitOut, PortfolioCapabilityOut,
    PortfolioContractOut, PortfolioCriterionOut, PortfolioEvidenceOut, PortfolioKpiOut,
    PortfolioMeasuredOut, PortfolioProjectOut, PortfolioTargetOut, PortfolioTraceLinkOut,
    PortfolioUnlinkedOut, store_error,
};
use crate::invoke::{ActionError, HandlerCtx};

fn project_out(project: store::capability_portfolio::PortfolioProject) -> PortfolioProjectOut {
    PortfolioProjectOut {
        id: project.id,
        key: project.key,
        name: project.name,
        status: project.status,
    }
}

fn contract_out(contract: store::capability_portfolio::PortfolioContract) -> PortfolioContractOut {
    PortfolioContractOut {
        id: contract.id,
        project_id: contract.project_id,
        kind: contract.kind,
        phase_code: contract.phase_code,
        title: contract.title,
        status: contract.status,
    }
}

fn benefit_out(benefit: store::capability_portfolio::PortfolioBenefit) -> PortfolioBenefitOut {
    PortfolioBenefitOut {
        id: benefit.id,
        reference: benefit.reference,
        status: benefit.status,
        project_id: benefit.project_id,
    }
}

fn evidence_out(evidence: store::capability_portfolio::PortfolioEvidence) -> PortfolioEvidenceOut {
    PortfolioEvidenceOut {
        id: evidence.id,
        subject_type: evidence.subject_type,
        subject_id: evidence.subject_id,
        spec_name: evidence.spec_name,
        verdict: evidence.verdict,
    }
}

fn trace_link_out(trace: store::capability_portfolio::PortfolioTraceLink) -> PortfolioTraceLinkOut {
    PortfolioTraceLinkOut {
        id: trace.id,
        from_type: trace.from_type,
        from_id: trace.from_id,
        to_type: trace.to_type,
        to_id: trace.to_id,
        kind: trace.kind,
    }
}

fn measured_out(measured: Measured) -> PortfolioMeasuredOut {
    PortfolioMeasuredOut {
        value: measured.value,
        measured_at: measured.measured_at,
        source: measured.source,
    }
}

fn kpi_out(kpi: Kpi) -> PortfolioKpiOut {
    PortfolioKpiOut {
        status: kpi.status().as_str().to_owned(),
        missing: kpi.missing().into_iter().map(str::to_owned).collect(),
        key: kpi.key,
        indicator: kpi.indicator,
        source: kpi.source,
        frequency: kpi.frequency,
        method: kpi.method,
        unit: kpi.unit,
        baseline: kpi.baseline.map(measured_out),
        reading: kpi.reading.map(measured_out),
        target: kpi.target.map(|target| PortfolioTargetOut {
            value: target.value,
            direction: target.direction.as_str().to_owned(),
            source: target.source,
        }),
    }
}

fn criterion_out(criterion: Criterion) -> PortfolioCriterionOut {
    PortfolioCriterionOut {
        criterion: criterion.name.to_owned(),
        value: criterion.value,
        unit: criterion.unit,
        share: criterion.share,
        missing: criterion.missing,
    }
}

/// `capabilities.portfolio` — aggregate delivery by C-ID over existing tables and trace links.
#[crate::action(
    name = "capabilities.portfolio",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn capabilities_portfolio(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CapabilityPortfolioIn,
) -> Result<CapabilityPortfolioOut, ActionError> {
    let action = "capabilities.portfolio";
    let portfolio =
        store::capability_portfolio::portfolio_tx(&mut *tx, ctx.tenant, input.portfolio_id)
            .await
            .map_err(|error| store_error(error, action, "portfolio"))?;
    Ok(CapabilityPortfolioOut {
        schema_version: store::capability_portfolio::PORTFOLIO_SCHEMA_VERSION.to_owned(),
        capabilities: portfolio
            .capabilities
            .into_iter()
            .map(|capability| PortfolioCapabilityOut {
                capability_id: capability.capability_id,
                code: capability.code,
                label: capability.label,
                status: capability.status,
                domain_id: capability.domain_id,
                domain_code: capability.domain_code,
                domain_label: capability.domain_label,
                owner_role: capability.owner_role,
                value_stream_stages: capability.value_stream_stages,
                goals: capability.goals,
                principles: capability.principles,
                projects: capability.projects.into_iter().map(project_out).collect(),
                contracts: capability.contracts.into_iter().map(contract_out).collect(),
                benefits: capability.benefits.into_iter().map(benefit_out).collect(),
                evidence: capability.evidence.into_iter().map(evidence_out).collect(),
                trace_links: capability
                    .trace_links
                    .into_iter()
                    .map(trace_link_out)
                    .collect(),
                kpis: capability
                    .assessment
                    .kpis
                    .into_iter()
                    .map(kpi_out)
                    .collect(),
                heat_map: capability
                    .assessment
                    .heat_map
                    .into_iter()
                    .map(criterion_out)
                    .collect(),
                assessment_errors: capability.assessment.errors,
            })
            .collect(),
        unlinked: PortfolioUnlinkedOut {
            projects: portfolio
                .unlinked
                .projects
                .into_iter()
                .map(project_out)
                .collect(),
            contracts: portfolio
                .unlinked
                .contracts
                .into_iter()
                .map(contract_out)
                .collect(),
            benefits: portfolio
                .unlinked
                .benefits
                .into_iter()
                .map(benefit_out)
                .collect(),
            evidence: portfolio
                .unlinked
                .evidence
                .into_iter()
                .map(evidence_out)
                .collect(),
        },
    })
}
