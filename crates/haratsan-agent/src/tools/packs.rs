use crate::AgentContext;
use haratsan_core::model::AgentMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ToolPack {
    Core,
    Analysis,
    Domain,
    GitRead,
    GitWrite,
    Forge,
    Security,
    Wiki,
    Docs,
    Web,
    Skills,
    Ssh,
    Build,
    Review,
    Mcp,
    Plan,
}

pub fn packs_for(ctx: &AgentContext) -> Vec<ToolPack> {
    if ctx.plan.enabled() {
        return vec![
            ToolPack::Core,
            ToolPack::Analysis,
            ToolPack::Domain,
            ToolPack::GitRead,
            ToolPack::Docs,
            ToolPack::Web,
            ToolPack::Skills,
            ToolPack::Wiki,
            ToolPack::Plan,
            ToolPack::Mcp,
        ];
    }
    match ctx.mode {
        AgentMode::Tests => {
            let mut packs = vec![
                ToolPack::Core,
                ToolPack::Analysis,
                ToolPack::Domain,
                ToolPack::GitRead,
                ToolPack::Docs,
                ToolPack::Web,
                ToolPack::Skills,
                ToolPack::Plan,
            ];
            if ctx.config.mcp.enabled {
                packs.push(ToolPack::Mcp);
            }
            packs
        }
        AgentMode::Coding => {
            let mut packs = vec![
                ToolPack::Core,
                ToolPack::Analysis,
                ToolPack::Domain,
                ToolPack::GitRead,
                ToolPack::GitWrite,
                ToolPack::Forge,
                ToolPack::Security,
                ToolPack::Wiki,
                ToolPack::Docs,
                ToolPack::Web,
                ToolPack::Skills,
                ToolPack::Build,
                ToolPack::Review,
                ToolPack::Ssh,
                ToolPack::Plan,
            ];
            if ctx.config.mcp.enabled {
                packs.push(ToolPack::Mcp);
            }
            packs
        }
    }
}

pub fn has_pack(packs: &[ToolPack], pack: ToolPack) -> bool {
    packs.contains(&pack)
}
