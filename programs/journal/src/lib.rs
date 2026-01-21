use anchor_lang::prelude::*;

declare_id!("Er8SwhevUzikikt9ABqGbAHQyP4MZdBwPz6ny7KbM94j");

#[program]
pub mod journal {
    use super::*;

    pub fn create_entry(
        ctx: Context<CreateEntry>, 
        title: String, 
        description: String,
    ) -> Result<()> {
        msg!("New Entry Created in the Journal");

        let journal_entry = &mut ctx.accounts.journal_entry;
        journal_entry.author = ctx.accounts.author.key();
        journal_entry.title = title;
        journal_entry.description = description;

        Ok(())
    }

    pub fn update_entry(
        ctx: Context<UpdateEntry>,
        _title: String,
        description: String,
    ) -> Result<()> {
        msg!("Updating the entry in the journal");
        let journal_entry = &mut ctx.accounts.journal_entry;
        journal_entry.description = description;
        Ok(())
    }

    pub fn delete_entry(_ctx: Context<DeleteEntry>, _title: String) -> Result<()> {
        msg!("Deleting the entry in the journal");

        Ok(())
    }

}


// data structure defined here
#[account]
#[derive(InitSpace)]
pub struct JournalEntry {
    pub author: Pubkey,
    #[max_len(30)]
    pub title: String,

    #[max_len(1000)]
    pub description: String,
}

#[derive(Accounts)]
#[instruction(title:String)]
pub struct CreateEntry<'info> {
    #[account(
        init,
        seeds=[title.as_bytes(), author.key().as_ref()],
        bump,
        payer = author,
        space = 8 + JournalEntry::INIT_SPACE
    )]
    pub journal_entry: Account<'info, JournalEntry>,

    #[account(mut)]
    pub author: Signer<'info>,
    pub system_program: Program<'info, System>
}

#[derive(Accounts)]
#[instruction(title:String)]
pub struct UpdateEntry<'info> {
    #[account(
        mut,
        seeds=[title.as_bytes(), author.key().as_ref()],
        bump,
        realloc = 8 + JournalEntry::INIT_SPACE,
        realloc::payer = author,
        realloc::zero = true,
    )]
    pub journal_entry: Account<'info, JournalEntry>,

    #[account(mut)]
    pub author: Signer<'info>,
    pub system_program: Program<'info, System>
}


#[derive(Accounts)]
#[instruction(title: String)]
pub struct DeleteEntry<'info> {
    #[account(
        mut,
        seeds=[title.as_bytes(), author.key().as_ref()],
        bump,
        close = author,
    )]
    pub journal_entry : Account<'info, JournalEntry>,

    #[account(mut)]
    pub author: Signer<'info>,
    pub system_program: Program<'info, System>
}

