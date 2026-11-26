# 関西国際空港 (KIX / RJBB) — 1mm精度 WebGPU + Rust/WebAssembly 3Dデジタルツイン

[![Deploy to GitHub Pages](https://github.com/GitHub30/kix/actions/workflows/deploy.yml/badge.svg)](https://github.com/GitHub30/kix/actions/workflows/deploy.yml)

**ライブデモ**: https://github30.github.io/kix/

Three.js などの外部 3D・UI ライブラリを一切使用せず、**純粋な WebGPU (WGSL) + Rust/WebAssembly + Vanilla JS/HTML/CSS** のみで構築した、関西国際空港（KIX / RJBB）の 1mm 精度・AAA フォトリアリスティック 3D デジタルツイン PWA です。

## 主な特徴

- **ゼロ依存アーキテクチャ**: Three.js / Babylon.js / React 等を不使用。Rust (`wasm32-unknown-unknown`) でジオメトリ生成・60Hz 交通シミュレーションを実行し、純粋な WebGPU API と WGSL シェーダーで直接描画。
- **1mm 精度の地理再現**: OpenStreetMap 実測データおよび AIP Japan 諸元に基づき、第1期島 (511 ha)・第2期島 (545 ha)・A/B 滑走路（3,500 m / 4,000 m）・誘導路・エプロン・連絡橋（3,750 m）・りんくうタウンを 1 mm 単位の整数座標 (`i32`) と相対カメラ原点（RTC）で高精度に再現。
- **建築・ランドマークの個別モデリング（非ボクセル）**:
  - **第1ターミナルビル**: レンゾ・ピアノ設計の全長 1,660 m の非対称エアフォイル銀翼大屋根、3D アーチトラス、V字支柱、4F 国際線出発ロビー（テフロン製気流セイル、A〜H チェックインアイランド、新宮晋氏モビール、テラコッタ・キャニオン）、ボーディングブリッジ。
  - **管制塔 (86.4 m) & 国土交通省庁舎**: Aフレーム構造・レドーム・連絡ブリッジ・高速道路ランプ。
  - **エアロプラザ・ホテル日航関西空港 & 関西空港駅**: ツインタワー、円形スカイブリッジ、リブ構造ガラスドーム。
  - **第2ターミナル (LCC)**: 波形アルミファサード、屋外搭乗動線、タラップ車、Peach A320neo フリート。
  - **スカイゲートブリッジR**: 鉄道・道路二層トラス構造、はるか・ラピート特急列車、連絡橋照明。
  - **関空メガソーラー**・**りんくうゲートタワービル (256.1 m)**・**観覧車**。
- **個別造形された航空機・車両・人物**:
  - ANA Boeing 787-9 / JAL Airbus A350-900 / Boeing 777-300ER / Peach A320neo（曲面レドーム、6面コックピット窓、ターボファン、24分割タイヤ・オレオ脚）。
  - トーイングトラクター、リムジンバス、関西空港特急、大阪湾コンテナ船。
  - 解剖学的曲面メッシュと GPU 骨格アニメーションによる地上マーシャラー（発光誘導灯連動）・旅客・パイロット。
- **物理ベースレンダリング (WebGPU / WGSL)**:
  - 4x MSAA + Reverse-Z 深度バッファ + 2カスケード PCF シャドウ。
  - Cook-Torrance GGX PBR、Rayleigh/Mie 物理大気散乱、大阪湾 Gerstner 波面＋GGX 反射、デュアルパス Kawase ブルーム & ACES Filmic トーンマッピング。
  - 朝焼け・快晴昼・大阪湾夕陽・関空夜景の連続時刻シミュレーション。
- **モバイル横画面フルスクリーン & PWA 対応**:
  - スマートフォン向けバーチャルジョイスティック・視点タッチパッド・高度操作 UI、自動フルスクリーン横画面モード。
  - Offline-First Service Worker + Web App Manifest 対応。

## 操作方法

- **PC**: マウスドラッグで視点回転、`W/A/S/D` で移動、`E/Q`（または `Space/Ctrl`）で上昇・下降、`Shift` で高速移動、ホイールで速度調整・ズーム、`1`〜`8` キーでカメラプリセット切替、`F` で全画面、`P` でシミュレーション一時停止。
- **モバイル**: 左バーチャルジョイスティックで移動、右エリアのスワイプで視点回転、右端ボタンで上昇・下降・高速切替。

## ローカルビルド

```bash
# Rust wasm32-unknown-unknown ターゲットが必要です
rustup target add wasm32-unknown-unknown

# WASM エンジンと dist/ 静的バンドルを生成
bash scripts/build.sh
```

`dist/` を任意の静的 HTTP サーバーで配信し、WebGPU 対応ブラウザで開いてください。
