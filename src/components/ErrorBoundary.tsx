import React from "react";

type Props = { children: React.ReactNode };
type State = { hasError: boolean; error?: Error };

export default class ErrorBoundary extends React.Component<Props, State> {
  state: State = { hasError: false };

  static getDerivedStateFromError(error: Error): State {
    return { hasError: true, error };
  }

  componentDidCatch(error: Error, info: React.ErrorInfo) {
    // Keep diagnostics in the browser console; never send secrets or user data.
    console.error("Bitcoin Lab UI rendering error", error, info.componentStack);
  }

  private recover = () => {
    this.setState({ hasError: false, error: undefined });
  };

  render() {
    if (this.state.hasError) {
      return (
        <main className="app-error" role="alert" aria-live="assertive">
          <section>
            <p className="eyebrow">BITCOIN LAB · RECOVERY</p>
            <h1>页面暂时无法正常显示</h1>
            <p>当前页面遇到渲染错误。你可以尝试恢复；如果问题持续，请刷新页面并向项目维护者提供控制台错误信息。</p>
            {import.meta.env.DEV && this.state.error && <pre>{this.state.error.message}</pre>}
            <div>
              <button className="primary" onClick={this.recover}>重新加载界面</button>
              <button className="secondary" onClick={() => window.location.reload()}>刷新页面</button>
            </div>
          </section>
        </main>
      );
    }
    return this.props.children;
  }
}
