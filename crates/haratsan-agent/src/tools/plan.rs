use super::{Tool, ToolKind, arg_str};
use crate::AgentContext;
use crate::plan_mode::PROPOSE_PLAN;
use anyhow::Result;
use haratsan_core::i18n::{self, Msg};
use serde_json::{Value, json};

pub struct ProposePlan;
impl Tool for ProposePlan {
    fn name(&self) -> &str {
        PROPOSE_PLAN
    }
    fn description(&self) -> &str {
        "Plan mode: submit an implementation plan (Markdown). Writes stay blocked until the user approves."
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "plan": {"type": "string", "description": "Markdown plan: steps, files, verification"}
            },
            "required": ["plan"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        if !ctx.plan.enabled() {
            anyhow::bail!("{}", i18n::t(Msg::ErrProposePlanPlanMode));
        }
        let plan = arg_str(args, "plan")?;
        ctx.plan.set_pending_plan(plan.clone());
        ctx.audit
            .record(PROPOSE_PLAN, "pending", "awaiting approval");
        Ok(i18n::tr(
            Msg::ProposePlanRecorded,
            &[("n", &plan.len().to_string()), ("plan", &plan)],
        ))
    }
}
