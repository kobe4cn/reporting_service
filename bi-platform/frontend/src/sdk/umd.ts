/**
 * InsightFlow SDK UMD 入口
 * 用于通过 <script> 标签直接在浏览器中使用
 */

// AMD define 类型声明
declare const define: {
  (deps: string[], factory: () => unknown): void;
  amd?: boolean;
};

import { InsightFlow, VERSION } from './index';

// UMD 模块定义
(function (root: any, factory: () => typeof InsightFlow) {
  if (typeof define === 'function' && (define as any).amd) {
    // AMD
    define([], factory);
  } else if (typeof module === 'object' && module.exports) {
    // CommonJS
    module.exports = factory();
  } else {
    // 浏览器全局变量
    root.InsightFlow = factory();
  }
})(typeof globalThis !== 'undefined' ? globalThis : typeof window !== 'undefined' ? window : this, function () {
  return InsightFlow;
});

export default InsightFlow;
export { VERSION };
