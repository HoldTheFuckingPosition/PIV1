//! Fixed active-source witness and modeled Stake minimum; no pool execution.
use anchor_lang::prelude::Pubkey;
use solana_stake_interface::{state::{StakeStateV2,Stake,Delegation,Meta,Authorized,Lockup},stake_flags::StakeFlags};
use piv1::{accounts::STAKE_PROGRAM_ID,integrations::jito_identity::{JITO_STAKE_POOL,JITO_STAKE_POOL_PROGRAM},state::WithdrawalLeg};
use super::{preparation_custody,oracle,custody::*,bootstrap_custody::LIST,
    support::kif_claim_custody::{BackingAccount,key}};
#[derive(Clone,Debug,PartialEq)]
pub struct Fixture {pub inner:preparation_custody::Fixture,pub stake:StakeStateV2,pub minimum:u64,pub index:u32}
impl Fixture {
    pub fn new(pending:u64,carry:u64,shared:bool)->Self {
        let mut inner=preparation_custody::Fixture::new(pending,carry,shared,0b101011);
        inner.base.pool.total_lamports=10_000_000;
        inner.base.pool.stake_withdrawal_fee=oracle::Fee{numerator:1,denominator:1000};
        inner.base.pool.preferred_withdraw_validator_vote_address=None;
        inner.base.custody.edit_config(|c|c.protected_principal_hwm_lamports=990_000);
        inner.base.sync();
        let rent=&inner.base.custody.rent;let vote=key(202);
        let withdraw=Pubkey::find_program_address(&[JITO_STAKE_POOL.as_ref(),b"withdraw"],&JITO_STAKE_POOL_PROGRAM).0;
        let source=Pubkey::find_program_address(&[vote.as_ref(),JITO_STAKE_POOL.as_ref()],&JITO_STAKE_POOL_PROGRAM).0;
        let stake=StakeStateV2::Stake(Meta{rent_exempt_reserve:rent.minimum_balance(200),
            authorized:Authorized{staker:withdraw,withdrawer:withdraw},lockup:Lockup::default()},
            Stake{delegation:Delegation{voter_pubkey:vote,stake:5_000_000,activation_epoch:40,..Delegation::default()},credits_observed:17},StakeFlags::empty());
        inner.base.custody.accounts[OPERATIONAL_SOL].lamports=rent.minimum_balance(0)+rent.minimum_balance(200)+rent.minimum_balance(WithdrawalLeg::SPACE)+99;
        inner.base.custody.accounts.extend([
            BackingAccount{key:STAKE_PROGRAM_ID,owner:key(211),lamports:1,data:vec![9;37],signer:false,writable:false,executable:true},
            BackingAccount{key:source,owner:STAKE_PROGRAM_ID,lamports:rent.minimum_balance(200)+5_000_000,
                data:vec![],signer:false,writable:false,executable:false}]);
        let mut f=Self{inner,stake,minimum:100,index:0};f.sync_source();f
    }
    pub fn source(&self)->usize{self.inner.base.custody.accounts.len()-1}
    pub fn sync_source(&mut self){
        let source=self.source();let mut data=borsh1::to_vec(&self.stake).unwrap();data.resize(200,0xa5);
        self.inner.base.custody.accounts[source].data=data;
        let StakeStateV2::Stake(_,stake,_)=self.stake else{return;};
        let mut record=vec![0;73];record[..8].copy_from_slice(&self.inner.base.custody.accounts[source].lamports.to_le_bytes());
        record[16..24].copy_from_slice(&self.inner.base.clock.epoch.to_le_bytes());record[41..73].copy_from_slice(stake.delegation.voter_pubkey.as_ref());
        let mut list=vec![2];list.extend(1_u32.to_le_bytes());list.extend(1_u32.to_le_bytes());list.extend(record);
        self.inner.base.custody.accounts[LIST].data=list;
    }
    pub fn data(&self)->Vec<u8>{let mut data=b"PIV1PW01".to_vec();data.push(1);data.extend(self.index.to_le_bytes());data}
}


use piv1::{events::DistributionPrepared, state::{ActiveDistribution, DistributionLifecycle}};
pub fn economics(f: &Fixture) -> (u64, [u64; 5], u64, u64, u64) {
    let c = f.inner.base.custody.config();
    let value = c.accounted_historical_sol_lamports + if f.inner.base.pool.pool_token_supply == 0 { 0 } else {
        (u128::from(c.accounted_historical_jitosol_units) * u128::from(f.inner.base.pool.total_lamports)
            / u128::from(f.inner.base.pool.pool_token_supply)) as u64 };
    let gross = (value + c.next_cycle_yield_lamports).saturating_sub(c.protected_principal_hwm_lamports);
    let htfp = gross * 5900 / 10000; let compound = gross * 1950 / 10000;
    let team = gross * 1950 / 10000; let kif = gross * 200 / 10000;
    let split = [htfp, compound, team, kif, gross - htfp - compound - team - kif];
    let out = htfp + team + kif; let pending = c.accounted_pending_sol_lamports.min(out);
    (value, split, gross, pending, c.next_cycle_yield_lamports.min(out-pending))
}
pub fn plans(f: &Fixture) -> Vec<(usize,u64)> {
    let (_, _, _, pending, carry) = economics(f);
    [(PENDING_SOL,pending),(PRINCIPAL_SOL,carry)].into_iter().filter(|(_,v)| *v != 0).collect()
}
pub fn raw_prefix(f: &Fixture, count: usize) -> Fixture {
    let mut out=f.clone(); for (source,amount) in plans(f).into_iter().take(count) {
        out.inner.base.custody.accounts[source].lamports -= amount;
        out.inner.base.custody.accounts[ESCROW_SOL].lamports += amount;
    } out
}
pub fn max_position_debit(held:u64,total:u128,supply:u128,budget:u64)->(u64,u64){
    let value=|units|u128::from(units)*total/supply;
    let before=value(held);
    let debit=|spent|before-value(held-spent);
    let(mut lo,mut hi)=(0,held);
    while lo<hi {
        let gap=hi-lo;let mid=lo+gap/2+gap%2;
        if debit(mid)<=u128::from(budget){lo=mid;}else{hi=mid-1;}
    }
    (lo,u64::try_from(debit(lo)).unwrap())
}
pub fn expected(f: &Fixture,known_minimum:Option<u64>) -> (Fixture,DistributionPrepared) {
    let c=f.inner.base.custody.config(); let (value,s,gross,pending,carry)=economics(f);
    let outgoing=s[0]+s[2]+s[3];let budget=outgoing-pending-carry;
    let pool=&f.inner.base.pool;let t=u128::from(pool.total_lamports);let supply=u128::from(pool.pool_token_supply);
    let (target,debit)=max_position_debit(c.accounted_historical_jitosol_units,t,supply,budget);
    let fee=|q:u64|->u64{if pool.stake_withdrawal_fee.numerator==0{0}else{
        ((u128::from(q)*u128::from(pool.stake_withdrawal_fee.numerator)+u128::from(pool.stake_withdrawal_fee.denominator)-1)
            /u128::from(pool.stake_withdrawal_fee.denominator)) as u64}};
    let redeem=|q:u64|->u64{(u128::from(q-fee(q))*t/supply)as u64};
    let minimum=known_minimum.unwrap_or_else(||{
        let (mut low, mut high)=(1, pool.pool_token_supply);
        assert!(redeem(high)>=f.minimum);
        while low<high {
            let mid=low+(high-low)/2;
            if redeem(mid)<f.minimum { low=mid+1; } else { high=mid; }
        }
        low
    });
    let legs=target/minimum;let reserve=if pool.stake_withdrawal_fee.numerator==0{0}else{legs-1};
    let lower=(u128::from(target-fee(target)-reserve)*t/supply) as u64-(legs-1);
    let round_floor=(u128::from(lower)*u128::from(10000-c.configured_slippage_bps)/10000) as u64;
    let dust=budget-debit;let delta=s[1]+s[4]+dust;
    let mut next=raw_prefix(f,plans(f).len());
    next.inner.base.custody.edit_config(|n| {n.next_distribution_sequence+=1;
        n.last_successful_preparation_at=Some(f.inner.base.clock.unix_timestamp);n.next_cycle_yield_lamports=0;});
    // Independent complete round oracle, without calling the production transition.
    let mut r=ActiveDistribution::new_idle(f.inner.round().bump);r.last_completed=f.inner.round().last_completed;
    r.version=f.inner.round().version;
    r.lifecycle=DistributionLifecycle::WithdrawalActive;r.active_sequence=c.next_distribution_sequence;
    r.prepared_at=f.inner.base.clock.unix_timestamp;r.prepared_slot=f.inner.base.clock.slot;r.prepared_epoch=f.inner.base.clock.epoch;
    r.old_protected_principal_lamports=c.protected_principal_hwm_lamports;
    r.historical_jitosol_units=c.accounted_historical_jitosol_units;r.historical_sol_lamports=c.accounted_historical_sol_lamports;
    r.historical_value_lamports=value;r.snapshot_pool_total_lamports=f.inner.base.pool.total_lamports;
    r.snapshot_pool_token_supply=f.inner.base.pool.pool_token_supply;
    r.snapshot_withdrawal_fee_numerator=f.inner.base.pool.stake_withdrawal_fee.numerator;
    r.snapshot_withdrawal_fee_denominator=f.inner.base.pool.stake_withdrawal_fee.denominator;
    r.gross_yield_lamports=gross;r.prior_next_cycle_yield_lamports=c.next_cycle_yield_lamports;
    r.htfp_gross_obligation_lamports=s[0];r.permanent_compound_lamports=s[1];
    r.team_owner_gross_obligation_lamports=s[2];r.kif_gross_obligation_lamports=s[3];r.split_dust_lamports=s[4];
    r.outgoing_gross_obligation_lamports=outgoing;r.pending_sol_snapshot_lamports=c.accounted_pending_sol_lamports;
    r.pending_sol_used_lamports=pending;r.stored_residual_hwm_floor_lamports=c.protected_principal_hwm_lamports+delta;
    r.stored_slippage_bps=c.configured_slippage_bps;r.recorded_escrow_available_lamports=pending+carry;
    r.fixed_jitosol_withdrawal_target_units=target;r.snapshot_leg_input_floor_units=minimum;
    r.maximum_useful_legs=legs;r.stored_round_minimum_native_lamports=round_floor;r.snapshot_conversion_dust_lamports=dust;
    r.outstanding_active_round_liability_lamports=outgoing;r.htfp_recipient=c.htfp_recipient;r.team_owner_recipient=c.team_owner_recipient;
    r.guardian_registry=c.guardian_registry;r.guardian_registry_revision=f.inner.registry.revision;r.guardian_keys=f.inner.registry.guardian_keys;
    r.kif_period_id=((f.inner.base.clock.unix_timestamp-c.kif_anchor_timestamp)/2_592_000) as u64;
    r.kif_eligibility_bitmap=f.inner.rewards.iter().enumerate().fold(0,|mask,(i,v)| mask | if v.last_active_period==Some(r.kif_period_id) {1<<i}else{0});
    r.kif_active_guardian_count=r.kif_eligibility_bitmap.count_ones() as u8;
    r.kif_carry_input_lamports=c.collective_kif_carry_lamports;r.proposed_hwm_delta_lamports=delta;
    r.proposed_hwm_after_settlement_lamports=c.protected_principal_hwm_lamports+delta;
    if r.version<ActiveDistribution::SWAP_VERSION {
        next.inner.set_round(r);
    }else{
        next.inner.base.custody.accounts[ROUND].data=
            piv1::state_persistence::StateEnvelope::distribution(&r).unwrap().as_bytes().to_vec();
    }
    let event=DistributionPrepared {config:f.inner.base.custody.accounts[CONFIG].key,sequence:c.next_distribution_sequence,
        gross_yield_lamports:gross,outgoing_lamports:outgoing,pending_sol_used_lamports:pending,
        prior_yield_used_lamports:carry,kif_eligibility_bitmap:r.kif_eligibility_bitmap};(next,event)
}
