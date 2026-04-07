use anchor_lang::prelude::*;
use anchor_lang::system_program;

declare_id!("8qzsLvEjZ1mDbASSLnp4vqVuArNyGqbozgkAfM3pW999");

#[program]
pub mod crowdfunding {
    use super::*;

    pub fn create_campaign(ctx: Context<CreateCampaign>, goal: u64, deadline: i64) -> Result<()> {
        let clock = Clock::get()?;
        require!(deadline > clock.unix_timestamp, ErrorCode::InvalidDeadline);

        let campaign = &mut ctx.accounts.campaign;

        campaign.creator = ctx.accounts.creator.key();
        campaign.goal = goal;
        campaign.deadline = deadline;
        campaign.raised = 0;
        campaign.claimed = false;

        msg!("Campaign created: goal={}, deadline={}", goal, deadline);
        Ok(())
    }

    pub fn contribute(ctx: Context<Contribute>, amount: u64) -> Result<()> {
        let clock = Clock::get()?;
        require!(ctx.accounts.campaign.deadline > clock.unix_timestamp, ErrorCode::CampaignEnded);
        
        let cpi_program = ctx.accounts.system_program.to_account_info();
        let cpi_accounts = system_program::Transfer {
            from: ctx.accounts.contributor.to_account_info(),
            to: ctx.accounts.vault.to_account_info(),
        };
        let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
        system_program::transfer(cpi_context, amount)?;
        
        let campaign = &mut ctx.accounts.campaign;
        campaign.raised += amount;

        // utk kontribusi per user
        let contribution_data = &mut ctx.accounts.contribution;
        contribution_data.amount += amount;

        msg!("Contributed: {} lamports, total={}", amount, campaign.raised);
        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>) -> Result<()> {
        let clock = Clock::get()?;
        let current_time = clock.unix_timestamp;

        let total_amount = ctx.accounts.campaign.raised;
        
        {
            let campaign = &ctx.accounts.campaign;
            require!(campaign.claimed == false, ErrorCode::CampaignClaimed);
            require!(campaign.raised >= campaign.goal, ErrorCode::CampaignFailed);
            require!(campaign.deadline <= current_time, ErrorCode::NotYet);
            // require!(campaign.creator == ctx.accounts.creator.key(), ErrorCode::IsNotCreator);
        }

        let campaign_key = ctx.accounts.campaign.key();
        let bump = ctx.bumps.vault;
        let seeds = &[b"vault", campaign_key.as_ref(), &[bump]];

        let signer = &[&seeds[..]];

        let cpi_program = ctx.accounts.system_program.to_account_info();
        let cpi_accounts = system_program::Transfer {
            from: ctx.accounts.vault.to_account_info(),
            to: ctx.accounts.creator.to_account_info(),
        };
        let cpi_context = CpiContext::new_with_signer(
            cpi_program,
            cpi_accounts,
            signer,
        );

        system_program::transfer(cpi_context, total_amount)?;

        let campaign = &mut ctx.accounts.campaign;
        campaign.raised = 0;
        campaign.claimed = true;

        msg!("Withdrawn: {} lamports", total_amount);
        Ok(())
    }

    pub fn refund(ctx: Context<Refund>) -> Result<()> {
        let clock = Clock::get()?;
        let current_time = clock.unix_timestamp;

        let campaign = &ctx.accounts.campaign;
        let contribution = &ctx.accounts.contribution;

        require!(current_time >= campaign.deadline, ErrorCode::NotYet);
        require!(campaign.raised < campaign.goal, ErrorCode::CampaignSucceeded);
        require!(contribution.amount > 0, ErrorCode::NoContribution);

        let amount_to_refund = contribution.amount;
        let campaign_key = ctx.accounts.campaign.key();
        let bump = ctx.bumps.vault;

        let seeds = &[
            b"vault", 
            campaign_key.as_ref(),
            &[bump],
        ];
        let signer = &[&seeds[..]];

        let cpi_program = ctx.accounts.system_program.to_account_info();
        let cpi_accounts = system_program::Transfer {
            from: ctx.accounts.vault.to_account_info(),
            to: ctx.accounts.contributor.to_account_info(),
        };
        let cpi_context = CpiContext::new_with_signer(
            cpi_program,
            cpi_accounts,
            signer,
        );
        system_program::transfer(cpi_context, amount_to_refund)?;

        let contribution_data = &mut ctx.accounts.contribution;
        contribution_data.amount = 0;

        msg!("Refunded: {} lamports", amount_to_refund);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct CreateCampaign<'info> {
    #[account(
        init,
        payer = creator,
        space = 8 + 32 + 8 + 8 + 8 + 1,
        seeds = [b"campaign", creator.key().as_ref()],
        bump,
    )]
    pub campaign: Account<'info, Campaign>,
    #[account(
        mut,
        seeds = [b"vault", campaign.key().as_ref()],
        bump,
    )]
    pub vault: SystemAccount<'info>,
    #[account(mut)]
    pub creator: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Contribute<'info> {
    #[account(
        mut,
        seeds = [b"campaign", campaign.creator.as_ref()],
        bump,
    )]
    pub campaign: Account<'info, Campaign>,
    #[account(
        mut,
        seeds = [b"vault", campaign.key().as_ref()],
        bump,
    )]
    pub vault: SystemAccount<'info>,
    #[account(
        init_if_needed,
        payer = contributor,
        space = 8 + 8,
        seeds = [b"contribution", campaign.key().as_ref(), contributor.key().as_ref()],
        bump,
    )]
    pub contribution: Account<'info, Contribution>,
    #[account(mut)]
    pub contributor: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(
        mut,
        seeds = [b"campaign", creator.key().as_ref()],
        bump,
        has_one = creator,
    )]
    pub campaign: Account<'info, Campaign>,
    #[account(
        mut,
        seeds = [b"vault", campaign.key().as_ref()],
        bump,
    )]
    pub vault: SystemAccount<'info>,
    #[account(mut)]
    pub creator: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Refund<'info> {
    #[account(
        mut,
        seeds = [b"campaign", campaign.creator.as_ref()],
        bump,
    )]
    pub campaign: Account<'info, Campaign>,
    #[account(
        mut,
        seeds = [b"vault", campaign.key().as_ref()],
        bump,
    )]
    pub vault: SystemAccount<'info>,
    #[account(
        mut,
        seeds = [b"contribution", campaign.key().as_ref(), contributor.key().as_ref()],
        bump,
    )]
    pub contribution: Account<'info, Contribution>,
    #[account(mut)]
    pub contributor: Signer<'info>,
    pub system_program: Program<'info, System>,
}


#[account]
pub struct Campaign {
    pub creator: Pubkey,
    pub goal: u64,
    pub raised: u64,
    pub deadline: i64,
    pub claimed: bool,
}

#[account]
pub struct Contribution {
    pub amount: u64,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Insufficient funds")]
    InsufficientFunds,
    #[msg("Deadline must be in the future")]
    InvalidDeadline,
    #[msg("Campaign has ended")]
    CampaignEnded,
    #[msg("Campaign goal not reached")]
    CampaignFailed,
    #[msg("Campaign goal reached, cannot refund")]
    CampaignSucceeded,
    #[msg("Deadline not reached yet")]
    NotYet,
    #[msg("Campaign has been claimed")]
    CampaignClaimed,
    #[msg("No contribution found to refund")]
    NoContribution,
}