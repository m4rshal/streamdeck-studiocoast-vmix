# vMix Plugin for Stream Deck

複数の名前付き vMix インスタンスを Stream Deck から操作するプラグインです。ライブ切り替え、タリー表示、キー操作の連続実行、オーディオ操作、ネットワーク監視を 1 つにまとめています。

プラグイン ID: `com.m4rshal.vmix` · 現在のマニフェストのバージョン: 0.2.1.0

## インストール

[GitHub Releases](https://github.com/m4rshal/streamdeck-studiocoast-vmix/releases) から配布パッケージをダウンロードするか、[ビルドガイド](docs/BUILD.md) に従って Windows 用パッケージを作成してください。`.streamDeckPlugin` ファイルを開くとインストールできます。

- Stream Deck 6.4 以降
- vMix の TCP API を有効化（既定のポートは 8099）
- Windows 10 以降。ソースのマニフェストは macOS 10.15 以降も宣言していますが、現時点で動作確認済みなのは Windows のパッケージのみです。ネットワークモニターは Windows 専用です。

**元のプラグインからの移行ですか？** UUID が変わっています。古いプラグインを削除する前に [移行手順](docs/MIGRATION.md) を読んでください。

## クイックスタート

1. vMix で **Settings → Web Controller → TCP API** を有効にします。
2. プラグインのプロパティインスペクターを開き、インスタンスを選びます。ローカル（`127.0.0.1:8099`）は最初から登録されています。リモートのインスタンスは **Manage instances** から追加します。
3. アクションを追加し、対象の入力、ミックス、バスを選びます。
4. Input Tally では、赤は Program、緑は Preview、紫は両方、暗いのはどちらでもない状態、斜線は接続できないインスタンスを示します。

## 機能

- Program / Preview、トランジション、オーバーレイ、出力の操作
- Input Tally、独立したフィードバックと順序付きのフィードバックルール
- Audio Fade Toggle: vMix 自身の音量ランプで、入力をフェードイン・フェードアウトします
- 複数の vMix インスタンスと、遅延付きの関数シーケンス
- オーディオ操作: ステレオメーター、dBFS、ピーク・クリップの保持、粗い・細かい音量調整
- ネットワークモニター: RX/TX のスループット、NIC の選択、スクロールする NIC 名とリンク状態の表示
- メディア、リプレイ、タイトル、スクリプト、ショートカットの操作

動作と制限事項は [使い方](docs/USAGE.md) を参照してください。

## Audio Fade Toggle

**Audio Fade Toggle** は、1 つのキーで 1 つの入力をフェードイン・フェードアウトします。

- 再生中: 音量を 0 までフェードアウトし、停止（一時停止して先頭に戻す）します。
- 停止中: 入力を再生し、音量を目標値までフェードインします。

フェードは vMix の `SetVolumeFade` で行うので、音量の変化は vMix 側で行われ、プラグインはフェード中に音量を送り続けません。再生中か停止中かは、XML のスナップショット（`state`）から判定します。

プロパティインスペクターの設定:

- **Fade In (ms)** / **Fade Out (ms)**: フェード時間。最大 60000 ms。
- **Target (%)**: フェードイン完了時の fader 値（0〜100）。
- **Mode**:
  - **Play / Stop**（既定）: 再生中に押すとフェードアウトして停止、停止中に押すとフェードイン。
  - **Play / Restart**: 再生中に押すと、クリップを先頭から再開してフェードインします。
  - **Loop / Stop**: Play / Stop と同じですが、フェードインの際にループも有効にします。
- **Play before Fade In**: フェードインの前に Play を送ります。オフにすると、音量だけを変えます（すでに再生中の入力向け）。
- **Pause after Fade Out**: フェードアウト後に一時停止し、先頭に戻します（`SetPosition` 0）。オフにすると、音量 0 のまま再生を続けます。

同じインスタンスでフェードの途中に押した場合は無視されます。対象の各インスタンスは、それぞれ独立してフェードします。キーを削除した場合や、インスタンスとの接続が切れた場合は、残りの手順を送らないので、後から一時停止が送られることはありません。

キーの表示:

- 再生中は点灯します。
- クリップの残り時間（尺 − 再生位置）を `mm:ss` で表示します。尺が分からない場合は「Fade In」または「Fade Out」を表示します。
- フェード中は、フェードの残り秒数（例: `1.2s`）をオレンジ色で表示します。
- タイトルのモードが「Input name」または「Legacy custom」のときは、タイトルを 1 行目に、残り時間を 2 行目に表示します。

## Windows のビルドとパッケージ化

リポジトリのルートで実行します。

```powershell
npm install -g @elgato/cli
streamdeck -version
.\publish.ps1 -Pack
```

出力先: `artifacts/plugin/com.m4rshal.vmix.streamDeckPlugin`

既存のビルドをパッケージ化するだけなら `.\publish.ps1 -PackOnly`、テスト・ビルド・ローカルへのインストールまで行うなら `.\update.ps1` を使います。前提条件とトラブルシューティングは [ビルド手順](docs/BUILD.md) を参照してください。

## ドキュメント

| ドキュメント                   | 内容                                                       |
| ------------------------------ | ---------------------------------------------------------- |
| [ビルド](docs/BUILD.md)         | ビルド、パッケージ化、インストール、トラブルシューティング |
| [使い方](docs/USAGE.md)         | アクションの動作とエンコーダーの仕様                       |
| [移行](docs/MIGRATION.md)       | 名前空間の変更と、プロファイルの注意点                     |
| [QA](docs/QA.md)                | 確認済みの結果、既知の問題、未確認の項目                   |
| [ロードマップ](docs/ROADMAP.md) | 今後の開発の優先順位（案）                                 |
| [変更履歴](CHANGELOG.md)        | 開発の履歴                                                 |

接続に失敗する場合は、インスタンスのカードとログを確認してください。

- Windows: `%APPDATA%\Elgato\StreamDeck\logs\com.m4rshal.vmix.log`
- macOS: `~/Library/Logs/ElgatoStreamDeck/com.m4rshal.vmix.log`

## ライセンス

[MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE)。元の作品は Shugo Kawamura / [MikanseiLaboratory](https://github.com/MikanseiLaboratory/streamdeck-studiocoast-vmix) によるもので、改変は m4rshal によるものです。詳細は [NOTICE](NOTICE) と [サードパーティの一覧](THIRD-PARTY-LICENSES.md) を参照してください。これは改変されたフォークです。サードパーティのライセンス確認は未完了なので、バイナリを公開配布する前に検証が必要です。
