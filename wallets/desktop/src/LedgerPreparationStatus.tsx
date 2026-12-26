import { useEffect, useState } from 'react';
import { useI18n } from './i18n';

export type LedgerPreparationProgress = {
  stage: string;
  height: number;
  targetHeight: number;
  elapsedMs: number;
  stalledMs: number;
};

// Native verification blocks until the node lookup and Ledger checks finish.
// Measure this stage locally, without guessing a completion percentage.
export function LedgerVerificationStatus() {
  const { t } = useI18n();
  const [seconds, setSeconds] = useState(0);
  useEffect(() => {
    const start = performance.now();
    const timer = window.setInterval(() => {
      setSeconds(Math.floor((performance.now() - start) / 1000));
    }, 1000);
    return () => window.clearInterval(timer);
  }, []);
  return <>
    <strong>{t('send.ledgerVerifying')}</strong>
    <small>{t('send.ledgerVerifyingHint')}</small>
    <small role="timer" aria-live="off">{t('home.syncStartingConnectionElapsed', { seconds })}</small>
  </>;
}

export default function LedgerPreparationStatus({ progress }: { progress: LedgerPreparationProgress }) {
  const { t } = useI18n();
  if (progress.stage === 'verifying-ledger') {
    return <LedgerVerificationStatus />;
  }
  if (progress.stage === 'preparing-transaction') {
    return <><strong>{t('send.transactionPreparing')}</strong><small>{t('send.transactionPreparingHint')}</small></>;
  }
  if (progress.stage === 'signing-sync' || progress.stage === 'viewing-sync') {
    return <>
      <strong>{t('send.ledgerSync')}</strong>
      <small>{t('send.ledgerSyncProgress', {
        height: progress.height.toLocaleString(),
        target: progress.targetHeight.toLocaleString(),
        remaining: Math.max(0, progress.targetHeight - progress.height).toLocaleString(),
      })}</small>
      <small>{t('send.ledgerSyncHint')}</small>
      {progress.stalledMs >= 15000 && <small>{t('send.ledgerSyncWaiting', { seconds: Math.floor(progress.stalledMs / 1000) })}</small>}
    </>;
  }
  return <>
    <strong>{t(progress.stage === 'connecting' ? 'send.ledgerConnecting' : 'send.preparing')}</strong>
    <small>{t(progress.stage === 'connecting' ? 'send.ledgerConnectHint' : 'send.ledgerHint')}</small>
  </>;
}
