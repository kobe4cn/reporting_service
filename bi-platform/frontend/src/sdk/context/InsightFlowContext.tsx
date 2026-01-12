/**
 * InsightFlow Context
 * SDK 嵌入组件的上下文提供者
 */

import { createContext, useContext, ReactNode } from 'react';
import type { InsightFlowSDKConfig } from '../types';

export interface InsightFlowContextValue {
  config: InsightFlowSDKConfig | null;
  token: string | null;
  isReady: boolean;
  version?: string;
}

export const InsightFlowContext = createContext<InsightFlowContextValue>({
  config: null,
  token: null,
  isReady: false,
});

export interface InsightFlowProviderProps {
  config: InsightFlowSDKConfig;
  token: string;
  children: ReactNode;
}

export function InsightFlowProvider({ config, token, children }: InsightFlowProviderProps) {
  return (
    <InsightFlowContext.Provider value={{ config, token, isReady: true }}>
      {children}
    </InsightFlowContext.Provider>
  );
}

export function useInsightFlowContext() {
  const context = useContext(InsightFlowContext);
  if (!context) {
    throw new Error('useInsightFlowContext must be used within InsightFlowProvider');
  }
  return context;
}

export const useInsightFlow = useInsightFlowContext;

export default InsightFlowContext;
