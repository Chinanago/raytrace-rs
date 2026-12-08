# 操作ガイド

基本の流れは「部品を読み込む → 配置する → 計算する → スクリーンで確認する」です。[README](../README.md)からWindows・macOS・Linux版を取得できます。各機能の対応条件は[機能と対応範囲](FEATURES.md)を参照してください。

| 操作 | 参照先 |
|---|---|
| 単位・座標系・ファイル形式の基本 | [基本ルールとファイル形式](#基本ルールとファイル形式) |
| 光源・レンズ・ロッドを配置する | [部品を組み合わせる](#部品を組み合わせる) |
| 光源の本数・分布を設定する | [光源と計算設定](#光源と計算設定)、[光源サンプリング](#光源サンプリング) |
| 分布・断面・半値幅・ROIを見る | [スクリーンの表示](#スクリーンの表示)、[光量の読み方](#光量の読み方) |
| 位置や波長を変えて比較する | [パラメーター走査](#パラメーター走査) |
| 保存・再計算する | [保存先](#保存先)、[計算記録と再計算](#計算記録と再計算) |
| 光線数・画素数・CAD精度を比較する | [収束確認](#収束確認) |
| CLI・セッション・解析・スキーマを使う | [コマンドライン](#コマンドライン) |
| AIエージェント・開いているGUIへ接続する | [AIエージェント（MCP）](#aiエージェントmcp) |
| カタログ・STEPを読み込む | [カタログとSTEPの読込](#カタログとstepの読込) |
| 同梱サンプルを見る | [サンプル](#サンプル) |

## 基本ルールとファイル形式

| 項目 | ルール |
|---|---|
| 長さ・角度 | 長さは mm、回転角は度（deg）。配置の回転は全体座標系で `Rx → Ry → Rz` の順に適用 |
| 波長 | CLI・JSON・MCP は **μm**（マイクロメートル）、**GUI の入力欄だけ nm**（ナノメートル） |
| 基準光量（100%） | `reference_plane` で指定した発射基準面の光線重み合計を 100% とする。受光率・光量収支はすべてこれに対する割合 |

扱う主なJSON形式は次の3つです（スキーマは `schemas/` にあります）。

| 形式 | 用途 | 補足 |
|---|---|---|
| 光学系JSON（`scene`） | `examples/*.json` のような単体光学系 | `doc.open` で開くと、1部品（ID: `system-1`）を持つ設計文書へ自動で包まれる |
| 設計JSON（`design` / `raytrace-design-v1`） | GUIの「保存…」や `doc.save` で保存する編集用の文書 | 部品定義の配列 `parts` と、配置の配列 `occurrences` で構成。IDは文書の `next_id` から連番払い出しされるため、空の文書にロッドを1つ追加すると部品が `rod-1`、配置が `rod-2` になる |
| 計算記録JSON（`run` / `raytrace-run-v1`） | `analysis.trace` や GUIの「計算結果を保存…」の出力 | 計算時点の条件と追跡結果を保持し、`run.replay` で再計算、`analysis.*` で後処理できる |

以下のCLI例では実行ファイルを Windows の `./raytrace-rs.exe`（macOS・Linux では `./raytrace-rs`）で表記しています。ソースからビルドした場合は `./target/release/raytrace-rs` に読み替えてください。複数行の `run -` 例は bash のヒアドキュメントで示しています（PowerShell ではファイル経由で `Get-Content req.jsonl | ./raytrace-rs.exe run -` のように渡します）。

## 部品を組み合わせる

1. 「ファイル → 新規の光学系」で空の光学系を作ります。
2. 部品一覧の「＋ 追加 → 光源のZMX…」で光源を読み込みます。光源内のレンズやガラス形状も部品に含まれます。
3. 「＋ 追加 → レンズのZMX…」でレンズを読み込みます。レンズの試験光源・像面を除き、光学面と材料を追加します。
4. 「＋ 追加 → ロッド」でロッドを追加し、幅X・幅Y・長さと材料を設定します。
5. 「＋ 追加 → スクリーン」で観測面を追加し、配置して「計算する」を押します。

図の丸印をドラッグして、選んだ投影の2軸方向へ部品を移動できます。左側のX/Y/Z・「傾き」では位置と回転を数値指定します。光路図はZ–X／Z–Y／X–Y投影に対応し、縦横を同じ縮尺で表示します。「表示」メニューから縦横を独立した縮尺に切り替えられます。配置を変えると古い光線を隠し、再計算後に更新します。

ホイールでカーソル位置を中心に拡大し、背景のドラッグ、右ボタンまたは中ボタンのドラッグで表示範囲を移動できます。「選択へ」で選択部品を拡大し、「全体」で光学系全体の表示へ戻ります。表示範囲は投影ごとに保ち、表示操作は部品の座標を変更しません。

上部の戻す／やり直すボタン、`Ctrl+Z`、`Ctrl+Shift+Z`／`Ctrl+Y`で配置編集を戻せます。一連のドラッグや数値入力は1操作として扱います。テキスト入力中はその欄の編集を優先します。履歴は最大64操作、CAD形状を含む保存量は約128 MiBを目安に古い操作から整理します。部品の「操作 → 部品を複製」でコピーを作れます。計算時の配置へ戻ると、その結果の光路を再表示します。光線数（プレビュー／指定本数）の切り替えは文書の変更ではないため、戻す対象に含まれません。履歴はセッションが持ち、GUIで行った編集は `session.log`（[セッションで文書を編集する](#セッションで文書を編集する)）で確認・再現できます。

配置の基準は、光源が発光配列の中心、レンズが最初の光学面の頂点、ロッドが入口中心です。部品一覧のチェックで有効／無効を切り替え、選択部品の「操作 → 部品を削除」で取り除けます。光源を選ぶと本数・波長・分布・サンプリング、ロッドを選ぶと寸法と波長依存の材料、スクリーンを選ぶと寸法と画素数を編集できます。単体のZMXやJSONでは光源と各光学面を選んで編集します。

組立光学系は非シーケンシャルで追跡します。各部品の内部形状・波長依存の材料を維持し、全体で材料番号を割り当てます。円形口径の軸上逐次レンズには、各面の口径端を結ぶ円筒／円錐側面を追加します。側面形状はこの幾何近似に基づくため、実部品の有効径と形状に合わせて確認してください。

「保存…」は部品の元定義・配置・材料・ロッド寸法を含むJSONを保存します。「開く…」で、元のZMXやSTEPを開き直さずに復元できます。組立光学系のZMX書出しは未対応です。

組立サンプルは「ファイル → サンプルを開く → 光源＋レンズ＋ロッド」からも開けます。

## 光源と計算設定

「光学系」では、左に部品一覧と選択部品の設定、中央に光路図を表示します。光源を選ぶと本数・波長・分布・サンプリングを編集できます。Source Diodeの超Gaussian係数と非点収差は「分布と非点収差」、逐次系の照準方式と瞳補正は「視野と瞳」で開きます。

光線数と追跡方式は「計算設定」で指定します。最初は各光源256本までのプレビューで配置を確認し、分布を調べるときに指定本数へ切り替えます。光路図に表示する光線は合計64本までのサンプルです。

「スクリーン」で観測面を選んで分布を確認します。ZMXの対応条件は「読込レポート」、光量収支はスクリーンの「光量の内訳」から開けます。

## スクリーンの表示

「スクリーン」タブで観測面を選び、「ピーク = 1」と「基準光量比 [%]」を切り替えられます。基準光量比は発射基準面の光量に対する各画素の積算光量です。色目盛は線形／平方根から選びます。表示の変更は再追跡を必要とせず、元の光量と光量収支を保持します。配置・条件を変更した後は前回の結果であることを表示します。

「半値幅」で、X・Y断面の半値交点を赤い破線で示し、FWHMをmmで表示します。初期の断面は最大画素を通ります。「断面位置・ROI」で任意の局所座標を指定すると、最も近い画素列へ移ります。半値は各断面の最大値の50%です。「断面」で両方向のプロファイルを同じ画面内に表示します。座標はスクリーンの局所座標です。

「表示範囲」で基準光量比の上端を固定できます。「ファイル → スクリーンを書き出す…」は、元の画素光量・基準光量比・mm²当たりの光量比をCSVへ、X/Y断面を別CSVへ、分布をPNGへ保存します。基準面・座標・正規化・表示範囲・計算条件も同じフォルダーに記録します。

半値交点は画素中心の値を線形補間して求めます。断面に複数の山がある場合は、最大ピークの両側で最初に半値へ達する位置を採ります。同じ最大値が複数ある場合は、画素配列の先頭（Yの小さい行、Xの小さい列）を選びます。交点が両側に揃わない方向は「半値交点不足」、受光ゼロは「受光なし」と表示します。幅の解釈には表示された画素寸法を併せて確認してください。

ROIは指定基準面の光量に対する割合を先に表示し、面積[mm²]と平均光量比[%/mm²]を併記します。指定矩形をスクリーン内へ切り詰め、端の画素は重なる面積で按分します。画素内で密度が一定とする後処理です。出力の `postprocessing.json` に範囲・計算法・実際の断面位置を、`selected_x_profile.csv`／`selected_y_profile.csv` に選択断面を保存します。元の画素CSVも保持します。

## 光量の読み方

`reference_plane` で指定した発射基準面の光線重み合計を100%とします。複数光源・波長の合計は各光源の `total_weight` の和です。検出器マップは画素内の積算光量で、照度密度を求めるには画素面積で割ります。

非シーケンシャル追跡は光量の大きい未処理分岐から進め、発射光線ごとの計算回数上限で強い反射を取り残す影響を抑えます。上限到達時は、残った光量を未解決分として保持します。非球面は区間ごとの単調性と曲率の上界を使って交点を絞り込み、かすめる入射でも直前の面の拾い直しを抑えます。

CADの媒質判定には三角形の幾何法線を使います。補間した光学法線が境界の表裏と食い違う反射・屈折を作る場合は幾何法線へ切り替え、面ごとの `normal_fallbacks` とGUIの診断に回数を記録します。切替が多い面はCAD分割精度を変えて結果を確認します。

光量収支は、検出器到達、追跡領域外、幾何学的な外れ、界面・内部吸収、逐次追跡で追わない界面反射と全反射による終了、分岐・深さの打切り、数値的な未解決分に分けて記録します。これらの和を発射光量と照合します。

非シーケンシャルの面別値は、同じ面への複数回の入射を積算します。`numerical_failure` は未解決の面交差、`medium_mismatch` は媒質境界の不整合です。非球面の斜入射は区間を分割して最も近い交点を探し、探索上限に達した光量を未解決分として記録します。

GUIの「光量の内訳 → 追跡の診断」から、未解決・媒質不整合・打切りの光量、原因の面、代表光線の位置・方向・波長を確認できます。「配置で確認」で対応する部品を選択します。記録する代表例は最大64グループとし、保存上限を超えた分岐の数と光量も集計します。分岐数は同じ発射IDの重複を含みます。

## パラメーター走査

選択部品の「操作 → この部品の値を走査…」、または「ファイル → パラメーター走査…」で専用画面を開きます。部品の位置・角度、ロッドの幅・長さ、単体モデルの面の位置・角度、全光源の計算波長から1項目を選び、範囲と点数または値の一覧を指定します。GUIの波長単位はnm、計画JSONではμmです。

「2軸の走査・値の連動」を開くと、第2軸の値一覧と、`連動先 = 連動元 × 係数 + 差分` を設定できます。差分は計画JSONの単位（mm・deg・μm）で指定します。「距離・差分を保つ連動を追加」は現在の差分を初期値に使います。連動は同じ単位の項目間で設定でき、循環・連動先の重複・走査軸との競合を計算前に検査します。2軸は全組合せを計算します。

各ケースは同じ光源方式とseedを使い、受光量・半値幅・追跡時間・失敗理由を記録します。完了ケースの「表示」で、保存した結果と配置を開けます。「2ケースを比較」では分布とX/Y断面を並べ、共通の基準光量比と表示上端で比較します。比較するスクリーンはA/Bそれぞれで選べます。半値幅や表示設定の変更は追跡後の処理です。

計算中は完了した発射光線数を表示し、「中止」で停止できます。単発計算では前回の完了結果を保持します。走査は完了したケースを保存し、計算途中だったケースを未完了へ戻します。「走査記録を開く… → 未完了のケースを再開」で続行でき、完了・失敗が確定したケースを維持します。走査記録は同じソフトの版で再開します。各ケースは合計200万光線、計画全体は256ケースが上限です。

```powershell
./raytrace-rs.exe study.scan model.path=examples/sequential_lens.json plan:=@scan_plan.json output=results/focus_scan
./raytrace-rs.exe study.resume directory=results/focus_scan
```

`scan_plan.json` の例です。部品は配置のID（`design` の `occurrences[].id`。`doc.inspect` の出力JSONで確認できます）、面は部品の中の面の名前で指定します。軸番号は0から始まり、軸0/1/2はX/Y/Zです。`rays_per_source: null` は元の本数を使います。

```json
{
  "parameter": { "type": "surface_position", "surface": "screen", "axis": 2 },
  "values": [65.0, 68.5, 72.0],
  "secondary": { "parameter": { "type": "wavelength" }, "values": [0.45, 0.635] },
  "links": [],
  "threads": 4,
  "rays_per_source": 4096
}
```

組立モデルには `component_position`・`component_rotation`（`occurrence`・`axis`）、`rod_size`（`occurrence`・`axis`：幅X／幅Y／長さ。ロッド部品の寸法）を指定します。例：`{ "type": "component_position", "occurrence": "rod-4", "axis": 2 }`。移動・回転のない単体モデルは `surface_position`・`surface_rotation`（`surface`・`axis`）で面の位置・傾きを指定します。組立の部品の面は `occurrence` を加えて指定できます。波長は `{ "type": "wavelength" }` です。前の版の走査記録（`raytrace-scan-v1`）は再開できません。走査をやり直してください。

## 保存先

タイトルの点印は未保存の編集を表し、タイトルにカーソルを合わせると現在の保存先を確認できます。「ファイル → 最近開いたファイル」から読み直せます。計算記録JSONも「開く…」で配置と結果を表示できます。

明示入力の光線を含む記録では、GUIは保存済みの結果を表示し、「モデル光源で計算」で光源定義からの計算へ切り替えます。保存した入力光線を固定して再計算する場合はCLIの `run.replay` を使います。

設定・CADキャッシュ・GUI走査記録は、Windowsでは `%LOCALAPPDATA%/Raytrace`、macOSでは `~/Library/Application Support/Raytrace`、Linuxでは `$XDG_DATA_HOME/raytrace`（未設定なら `~/.local/share/raytrace`）に保存します。`RAYTRACE_DATA_DIR` で保存先を変更できます。設計・計算結果・スクリーンの出力先は保存時に指定します。

## 計算記録と再計算

CLIの計算結果とGUIの「ファイル → 計算結果を保存…」は、計算時点の設計文書・実際に使った光学系・光源条件・ソフトの版・追跡上限を結果と一緒に保存します。CSV入力では発射光線そのものを含み、元のCSVを開き直さずに再計算できます。

```powershell
./raytrace-rs.exe analysis.trace model.path=examples/sequential_lens.json overrides.rays_per_source:=1024 output=results/lens_run.json
./raytrace-rs.exe run.replay record.path=results/lens_run.json threads:=4 output=results/lens_replay.json
```

計算記録の形式は `raytrace-run-v1`、`schema_version` は2です（`schema.get name=run`）。既存の `report`・光量比・ベンチマーク欄に `calculation` を追加しています。再計算では出力先・スレッド数・繰返し回数・保存する光線情報を指定でき、記録した光学条件を維持します。GUIの光路表示用サンプルは計算記録から除き、再計算時に `paths:=N` で指定できます。配置の編集には設計JSON（`raytrace-design-v1`）を使います。

## 収束確認

光線数・seed・画素数・CAD分割精度を変えた計算を一括実行できます。既定は各光源256／1024／4096本、seed 42／43、64角画素、CAD分割精度0.02 mmです。

```powershell
./raytrace-rs.exe study.convergence model.path=examples/sequential_lens.json output=results/lens_convergence
./raytrace-rs.exe study.convergence model.path=model.zmx plan:=@plan.json output=results/cad_convergence
```

計画JSONの例です。空配列の `ray_counts`・`seeds`・`pixels` は元の設定を維持します。指定したseedは先頭光源へ割り当て、以後の光源は順に+1します。

```json
{
  "ray_counts": [256, 1024],
  "seeds": [42, 43],
  "pixels": [[32, 32], [64, 64]],
  "cad_deflections_mm": [0.02, 0.01],
  "threads": 4,
  "save_runs": true
}
```

`convergence.json` に受光量、光量収支、半値幅、画素寸法、三角形数、追跡時間、各ケースのエラーを保存します。ほかの条件を揃え、光線数・画素数の最大値、CAD分割精度の最小値、最初のseedをそれぞれ比較先とします。分布の差は、最大64角の共通画素へ面積比で集約した光量のL1差を、発射基準光量に対する割合で示します。細かい画素内の分布は一様と仮定した比較です。差分は感度の確認値で、収束の自動判定は行いません。

CAD分割精度を比較する場合はSTEP参照を持つ元のZMXを指定します。保存済みJSONのメッシュは、その保存時の分割を使います。`save_runs: true` ではケースごとの計算記録も保存し、`run.replay` で再計算できます。各ケースは合計200万光線、計画全体は256ケースが上限です。

## 光源サンプリング

既定は、領域内の偏りを抑える低偏差列の **Sobol列** です。seedで決まる線形行列スクランブルとデジタルシフトを加え、発光位置・出射方向・ダイオード配列の選択に別々の次元を使います。同じ設定とseedなら、同じ光線を生成します。

一様円板は面積、一様円錐は立体角に対して一様になるよう変換します。Source Diodeには逆累積分布関数を使い、発光領域の端で切ったGaussian／超Gaussian分布を保ちます。角度は前方の±90度内に制限し、光線数を増やしても同じseedのサンプル列の先頭を維持します。

光源ごとの本数を **256、1024、4096など2のべき乗** にすると、Sobol列の均等性を保てます。任意の本数も指定できますが、同じ均等性の保証はありません。GUIのプレビューは各光源256本が上限です。光路表示は全光源で合計64本を上限とし、各光源の列の先頭から順番に選びます。[Sobol列の性質](https://docs.scipy.org/doc/scipy/reference/generated/scipy.stats.qmc.Sobol.html)

各 `sources` 要素で方式とseedを指定できます。

```json
{
  "count": 4096,
  "sampling": "sobol",
  "seed": 42,
  "origin_mm": [0, 0, 0],
  "direction": [0, 0, 1],
  "disk_radius_mm": 1,
  "wavelength_um": 0.55,
  "medium": 0,
  "total_weight": 1
}
```

`"sampling": "pseudorandom"` で従来の疑似乱数方式に切り替えられます。v0.3以降は省略時にもSobolを使うため、以前の生成光線を再現する場合は `pseudorandom` を指定します。CSV入力の光線にはサンプリング設定を適用しません。

## コマンドライン

CLIの本体は、コマンドの登録表とセッションを持つエンジンです。GUIも同じコマンドを呼んで計算・読込・保存を行います。`--connect 接続ファイル` はGUIの共有セッションを選ぶ指定です。操作ごとの独自のオプションはなく、コマンド名は `<領域>.<動作>` 形式のID、引数はそのコマンドのパラメーター（リクエストJSONのフィールド）をそのまま指定します。

```powershell
./raytrace-rs.exe analysis.trace model.path=examples/sequential_lens.json threads:=4 output=results/lens.json
./raytrace-rs.exe doc.inspect model.path=lens.zmx output=results/lens.raytrace.json
./raytrace-rs.exe analysis.trace model.path=source.zmx overrides.wavelength_um:=0.465 overrides.rays_per_source:=4096 overrides.sampling=sobol output=results/source.json
```

| 書き方 | 意味 |
|---|---|
| `a.b=文字列` | フィールド `a.b` に文字列を入れる（パスなど） |
| `a.b:=JSON` | 数値・真偽値・配列などのJSONを入れる（`threads:=4`、`terminals:=true`） |
| `a.b:=@FILE.json` | ファイルの中身をJSONとして入れる（`plan:=@scan_plan.json`） |

`raytrace-rs --help` でコマンドの一覧（`command.list`）、`raytrace-rs analysis.trace --help` でそのコマンドのフィールド・型・既定値・説明（`command.describe`）を表示します。どちらもコマンドのスキーマから生成するため、書かれている内容がそのまま使えるフィールドです。スキーマにないフィールドは `invalid_request` になります。

### コマンド一覧

| ID | 種類 | 内容 |
|---|---|---|
| `app.version` | 問い合わせ | 版を返す |
| `command.list` / `command.describe` | 問い合わせ | コマンドの一覧／入力・出力スキーマ |
| `schema.get` | 問い合わせ | JSONスキーマを返す（`output` でファイルに書き出す） |
| `doc.new` / `doc.open` | 変更 | 新しい文書（空の組立、または `design`）／ZMX・設計JSON・光学系JSONを開いてセッションの文書にする |
| `doc.get` / `doc.inspect` | 問い合わせ | 文書（またはJSON Pointerで指した一部）／互換性レポート |
| `doc.save` / `doc.export_zmx` | 問い合わせ | 設計JSONの保存／ZMXの書出し |
| `doc.set` / `doc.replace` | 変更 | 文書の1か所の書換え／全体の置換 |
| `component.add` / `component.remove` / `component.duplicate` | 変更 | 部品の追加（ファイル・ロッド・スクリーン）／削除／複製 |
| `analysis.trace` | 長い計算 | 追跡して計算記録を返す |
| `analysis.budget` / `analysis.screen` | 問い合わせ | 計算記録の解析：光量収支／スクリーンの受光・ピーク・断面・半値幅・ROI |
| `run.replay` / `run.open` / `run.save` / `run.export_screen` | 長い計算・問い合わせ | 計算記録の再計算／読込／保存／スクリーンの書出し |
| `study.scan` / `study.resume` / `study.convergence` / `study.open` | 長い計算・問い合わせ | 走査／再開／収束確認／走査ディレクトリの読込 |
| `session.undo` / `session.redo` / `session.status` / `session.log` | 変更・問い合わせ | 取り消し／やり直し／版番号と履歴の状態／文書を開いてからの変更コマンドの記録 |

コマンドはこの表のドット区切りのIDだけで呼べます。以前の短い名前（`trace`・`inspect` など）は使えず、`invalid_request` で似たIDが示されます。

よく使う `analysis.trace` のフィールドは次の通りです。

| フィールド | 用途 |
|---|---|
| `model.path` | `.zmx`・設計JSON（`raytrace-design-v1`）・光学系JSON（`examples/*.json` のようなシーンJSON）のパス（`model.design:=@...`・`model.scene:=@...` でインライン指定も可）。省略するとセッションの文書 |
| `output` | 計算記録の保存先。省略すると保存せず、応答の概要だけを返します |
| `overrides.mode` / `sampling` / `rays_per_source` / `wavelength_um` / `ignore_coatings` | 追跡方式・サンプリング・各光源の本数・単色波長・未コート計算の上書き |
| `rays.csv` | 発射位置・方向・重み・波長を指定した光線CSV |
| `terminals` / `paths` | 終端光線／入力順で先頭N本の発射光線の光路を保存 |
| `preview_paths` | 表示用に光源ごとの先頭から光路を間引き、応答の `viewer_paths` に返す（計算記録の `report.paths` には上書きしない。`run.open viewer_paths:=true` でも同様に表示用光路を取得可） |
| `threads` / `repeat` / `warmup` | スレッド数、同じ光線の繰返し回数（中央値を出力）、計測前のウォームアップ |

### 計算記録の解析（`analysis.*`）

`analysis.trace` が返す概要は小さく、詳しい数値は計算記録（`output` のファイルや `include_record:=true`）に入っています。記録を自分で読む代わりに、`analysis.<ID>` で解析を呼びます。解析は登録制で、今あるのは次の2つです。どちらも `command.describe`・`--help` にフィールドが出ます。

| ID | 設定 | 結果 |
|---|---|---|
| `analysis.budget` | なし | 発射光量（`reference_weight`）、収支の各項目の光量と基準光量比（`entries`）、収支誤差（`relative_budget_closure_error`）、未解決分（`unresolved_percent_of_reference` = 数値失敗＋媒質不整合＋分岐打切り＋相互作用上限。収束確認の `unresolved_percent` と同じ定義）、スクリーンごとの受光（`detectors`）、面ごとの到達（`surfaces`） |
| `analysis.screen` | `detector`（添字か名前。省略は先頭）、`cursor_mm:=[x,y]`（断面の位置）、`roi:={"minimum_mm":[x,y],"maximum_mm":[x,y]}`、`include_profiles:=true` | 画素数・画素寸法・半サイズ、受光光量比、ピーク（光量・画素・位置）、X/Y断面の位置と半値幅（`x_slice`・`y_slice` の `fwhm_mm`。交点が見つからなければ `null`。下側・上側の交点、複数の山の印を含む）、ROIの積分（基準光量比・光量・面積・平均）、`include_profiles` で断面の画素値 |

どの解析も共通で次の規則に従います。

- **対象の記録（`run`）**：計算記録のパス（`run.path=...`）かインライン（`run.record:=@...`）を指定できます。省略すると、セッションが保持する直近1件の計算結果（`analysis.trace`・`run.replay`・`run.open` の結果）を使い、まだ計算していなければ `no_run` エラーになります。
- **版と鮮度（`run_revision` / `stale`）**：`run_revision` には計算時の文書版番号（外部記録や `model` 指定の追跡では `null`）、`stale` には計算後に文書が変わったか（変わっていれば `true`）が入ります。鮮度は計算時の文書との同一性で判定するため、Undo/Redoで元の文書に戻ると `stale: false` に戻ります（版番号自体は増え続け、`run_revision` は計算時の値を保ちます）。
- **状態確認とGUIとの一致**：直近の計算結果の有無と `stale` は `session.status` の `run` にも出ます。GUIのスクリーン画面も `analysis.screen` と同じ関数で計算した結果を描いています。

```bash
cat <<'EOF' | ./raytrace-rs run -
{"command":"doc.open","path":"examples/sequential_lens.json"}
{"command":"analysis.trace","overrides":{"rays_per_source":1024}}
{"command":"analysis.budget"}
{"command":"analysis.screen","cursor_mm":[0.0,0.0],"roi":{"minimum_mm":[-0.1,-0.1],"maximum_mm":[0.1,0.1]}}
EOF
./raytrace-rs analysis.screen run.path=results/lens.json detector=0 include_profiles:=true
```

### セッションで文書を編集する

`run` は、続けて渡したリクエストを**1つのセッション**で実行します。`doc.open` で開いた文書は、`model` を省略したコマンドの対象になり、`doc.set` などの変更コマンドで書き換え、`session.undo` で取り消せます。コマンドラインの1回の呼び出しは新しいセッションなので、その場合は従来どおり `model` を指定します。`model` を指定したコマンドは、セッションの文書を変えずにそのモデルだけを扱います。

```bash
cat <<'EOF' | ./raytrace-rs run -
{"command":"doc.open","path":"examples/sequential_lens.json"}
{"command":"analysis.trace","overrides":{"rays_per_source":1024},"output":"results/before.json"}
{"command":"doc.set","path":"/parts/@system-1/scene/surfaces/2/pose/translation_mm/2","value":70.0}
{"command":"analysis.trace","overrides":{"rays_per_source":1024},"output":"results/after.json"}
{"command":"session.undo"}
{"command":"doc.save","output":"results/lens.design.json"}
EOF
```

`doc.set` は、文書（`schema.get name=design` の形式）の1か所をJSON Pointerで指定して書き換えます。配列の要素は添字のほか `@<ID>` で指定できます（`/occurrences/@rod-4/pose/translation_mm/2`、`/parts/@optic-2/scene/surfaces/0/pose`）。ID は `doc.get` や `component.add` の応答で確認します。書き換えた文書が設計文書として読み直せて、展開（コンパイル）できたときだけ変更が確定します。失敗した変更は文書・履歴・版番号を変えません。`id`・`format`・`next_id` と、部品や配置の増減は `doc.set` では変更できません（`component.add`・`component.remove`・`component.duplicate` を使います）。

`doc.set`・`doc.replace`・`component.add`・`component.remove`・`component.duplicate` は、任意の `group`（文字列）も受け付けます。直前の変更と同じ `group` の変更（間に取り消し・やり直し・文書を開く操作がないとき）は、取り消しの1単位にまとまり、`session.undo` で最初の変更の前に戻ります。GUIはドラッグや1つの入力欄の入力を1つの `group` にしており、エージェントも関連する複数の編集（たとえば部品を追加して位置を決める）を同じ `group` で送れば1回で取り消せます。版番号は変更ごとに1増えます。取り消せる履歴は最大64操作・推定約128 MiBで、超えると古い操作から捨てます。

`session.log` は、文書を開いてから確定した変更を `{"base": {"command": ..., "params": ...}, "entries": [{"command": ..., "params": ...}, ...]}` で返します。`base` は文書を始めた `doc.open`・`doc.new`、`entries` はその後の `doc.set`・`component.*` などを古い順に並べたものです（`expected_revision` は含みません。取り消した変更は含まず、やり直すと戻ります。同じ `group` の中で同じ場所を繰り返し書き換えた `doc.set` は最後の1件です）。新しいセッションで `base` と `entries` を順に実行すると、同じ文書になります。GUIで行った編集も、エージェントがこの記録で確認・再現できます。

```bash
cat <<'EOF' | ./raytrace-rs run -
{"command":"doc.new"}
{"command":"component.add","kind":"rod","group":"rod"}
{"command":"doc.set","path":"/occurrences/@rod-2/pose/translation_mm/2","value":10.0,"group":"rod"}
{"command":"session.log"}
{"command":"session.undo"}
EOF
```

変更コマンドは `expected_revision` を受け付けます。セッションの版番号と一致しないときは `revision` エラーで拒否するため、GUIとエージェントが同じ文書を編集しても古い版へ上書きしません。版番号は応答の `revision` と `session.status` で確認でき、変更・取り消し・やり直しのたびに1増えます。`doc.save` はセッションの文書を保存し、`output` を省略すると開いたファイル（または前回の保存先）に上書きします。

### JSONの入出力

標準出力には、リクエストごとに1行のJSONを出力します。人向けの表示とエラー文は標準エラーへ出力します。

```json
{"ok":true,"command":"analysis.trace","revision":0,"result":{"output":"results/lens.json","launched_rays":2048,"detected_percent_of_reference":93.1, "...": "..."}}
{"ok":false,"command":"analysis.trace","revision":0,"error":{"code":"io","message":"lens.zmx の入出力に失敗しました: ..."}}
```

失敗時は終了コード1です。`error.code` は `io`・`invalid_json`・`invalid_request`・`usage`・`invalid_scene`・`design`・`zmx`・`plan`・`limit`・`cases_failed`・`cancelled`・`revision`・`no_document`・`history` などの固定の識別子で、`error.message` は日本語の説明です。`revision` はコマンド実行後のセッションの版番号です。走査や収束確認で一部のケースが失敗した場合は、`result` と `cases_failed` の両方を返します。追跡の `result` には光量収支の割合・検出器ごとの割合・収支誤差・警告、`doc.inspect` には `traceable` と互換性レポートを含みます。詳しい結果は `output` のファイルを読みます。

`run` でJSONリクエストを直接実行できます。`-` は標準入力で、複数のリクエストを続けて渡すと、それぞれの応答を1行ずつ返します。引数の形式と `run` は同じリクエストになります。

```powershell
./raytrace-rs.exe run request.json
'{"command":"analysis.trace","model":{"path":"examples/sequential_lens.json"},"overrides":{"rays_per_source":1024},"output":"results/lens.json"}' | ./raytrace-rs.exe run -
```

`include_record:=true` を付けると、計算記録そのものを `result.record` に含めます。

形式はリポジトリの [schemas/](../schemas/) にあり、`raytrace-rs schema.get name=scene` で応答の `result.schema` として、`schema.get name=scene output=scene.schema.json` でファイルとして取得できます。`schema.get output=DIR` は全件を書き出します。`request` と `response` はコマンドの登録表から生成します。

| スキーマ | 内容 |
|---|---|
| `request` / `response` | リクエストと標準出力の応答（コマンドごとの入力と結果） |
| `scene` | 光学系モデル（`examples/*.json` と同じ形式） |
| `design` | 設計文書JSON `raytrace-design-v1`（GUIの保存・`doc.save` の出力。部品と配置の一覧） |
| `run` | 計算記録（`analysis.trace`・`run.replay` の出力） |
| `scan_plan` / `scan` | 走査の計画と `scan.json` |
| `convergence_plan` / `convergence` | 収束確認の計画と `convergence.json` |
| `connection` | GUIのローカル接続先と認証トークンを持つ接続ファイル |

処理時間は、モデルの光源を使う場合は光線生成・追跡・集計を含みます。CSVや明示入力光線を保存した記録を使う場合は、追跡・集計を含みます。モデルの読込・準備、ファイル入出力、描画は計測から除きます。`warmup:=true` で計測前にウォームアップを1回行います。結果の `benchmark.timed_scope` に実際の計測範囲を保存します。

## AIエージェント（MCP）

Claude Code・Claude Desktop・Codexでの導入と設定は[AIから使う](AI.md)にまとめています。ここではサーバーの仕様を説明します。

`raytrace-rs mcp` は、AIエージェント向けのMCP（Model Context Protocol）サーバーを標準入出力で起動します。CLIの `run -` と同じコマンドを、セッションを保ったまま呼べます。エージェントは、文書を開き、`doc.set` や `component.*` で編集し、`analysis.trace` で追跡し、`session.undo` で戻す、という作業を続けて行えます。GUIと同じコマンドなので、できることも同じです。

各クライアントでの登録手順（絶対パス指定や `.mcpb` 拡張、Claude Code プラグイン）は[AIから使う](AI.md)を参照してください。標準出力にはプロトコルのメッセージだけを書き、ログは標準エラーに出します。対応するプロトコルの版は `2025-06-18`・`2025-03-26`・`2024-11-05` で、クライアントの版が対応していればそれを、そうでなければ最新を返します。`initialize` の前のリクエストも受け付けます。

**ツール**は次の4つです。コマンドごとのツールにしないのは、設計文書のスキーマが大きく、多数のツール定義に埋め込むとエージェントの文脈を圧迫するためです。コマンドを足すと、MCPの側を変えずに `execute` から使えるようになります。

| ツール | 引数 | 内容 |
|---|---|---|
| `list_commands` | なし | コマンドのID・種類（`query`・`mutation`・`job`）・要約の一覧 |
| `describe_command` | `command` | そのコマンドの入力（`input_schema`）と結果（`output_schema`）のJSONスキーマ |
| `execute` | `command`、`params`（省略可） | 1つのコマンドを実行する。応答はCLIと同じ `{ok, command, revision, result | error}` |
| `batch` | `requests`（`[{command, params}]`）、`stop_on_error`（既定 `true`） | 複数のコマンドを順に実行し、応答の一覧 `{ok, executed, requested, responses}` を返す |

エージェントは `list_commands` で一覧を見て、使い慣れないコマンドの前に `describe_command` でスキーマを確認します。結果は `structuredContent` とJSONのテキストの両方で返ります。コマンドの失敗（`ok: false`）は、ツールの結果として `isError: true` で返り、`error.code` と `error.message`（日本語）を含みます。JSON-RPCのエラーはプロトコルの誤り（不正なJSON `-32700`、未対応のメソッド `-32601`、不正な引数 `-32602`）だけに使います。

サーバーはプロセスごとにセッションを1つ持ちます。`doc.open` で開いた文書は、`model` を省略したコマンドの対象になり、版番号・取り消し履歴・`session.log` も `run -` と同じです。`execute` と `batch` の呼び出しは、受け取った順に1つずつ実行します。ZMXを開いたら、追跡の前に `doc.inspect` で `traceable` と互換性レポートを確認してください。ファイルの読み書きは、サーバーを起動した利用者の権限で行います。

```text
execute  {"command": "doc.open", "params": {"path": "examples/integrator_rod.json"}}
execute  {"command": "doc.set", "params": {"path": "/parts/0/scene/sources/0/count", "value": 256}}
execute  {"command": "analysis.trace", "params": {"output": "results/rod.json"}}
execute  {"command": "session.undo"}
```

長い計算（種類が `job` のコマンド）は作業スレッドで実行するため、実行中も `ping`、`list_commands`、`describe_command` と中止の通知に応答します。依頼の `_meta.progressToken` を指定すると、走査は終えたケース数、単独の追跡は処理した光線数を `notifications/progress` で通知します（光線数は約250 msごと）。`notifications/cancelled` で `requestId` を指定すると、実行中の計算を止め、その呼び出しの結果は `error.code` が `cancelled` の失敗になります。まだ始まっていない呼び出しは実行しません。`batch` の途中で中止すると、残りは実行せず `cancelled` の応答になります。標準入力が閉じると、受け取った呼び出しを終えてから終了コード0で終了します。

### 開いているGUIへ接続する

GUIとエージェントが同じ光学系を操作するときは、GUIを明示的に接続可能にして起動します。自分だけが使える既存のフォルダーに、まだ存在しない接続ファイルのパスを指定してください。

```powershell
raytrace-gui --automation-session C:/Users/me/Documents/raytrace/gui-session.json
raytrace-rs --connect C:/Users/me/Documents/raytrace/gui-session.json session.status
raytrace-rs --connect C:/Users/me/Documents/raytrace/gui-session.json doc.set path=/occurrences/@optic-2/pose/translation_mm/2 value:=25 expected_revision:=1
raytrace-rs --connect C:/Users/me/Documents/raytrace/gui-session.json analysis.trace overrides.rays_per_source:=1024 threads:=4 preview_paths:=64
```

最初の `session.status` が返した `revision` と、`doc.get` で確認したIDを使って編集します。上の `optic-2` と `1` は例です。文書を変えるすべてのコマンド（`doc.open`・`doc.new`・Undo/Redoを含む）に `expected_revision` が必要です。`run -` にも `--connect` を付けられます。

MCPは `raytrace-rs mcp --connect 接続ファイルの絶対パス` で起動します。クライアント設定の `args` を `["mcp", "--connect", "C:/Users/me/Documents/raytrace/gui-session.json"]` にすると、4つのツールの `execute`・`batch` がGUIのセッションを使います。コマンドや入力形式は単独起動と同じです。

外部から行った編集はGUIに表示され、GUIのUndo/Redoで戻せます。外部の追跡結果も光路・スクリーン表示と直近の解析結果に反映されます。問い合わせは文書の版を進めません。読込・計算の処理中もGUIの描画と文書の編集・保存・Undo/Redoは応答しますが、GUIから別の重い読込・計算は開始できません。処理中にセッションが変わった場合、古い状態の確定を `revision` エラーで拒否します。状態を読み直して次の操作を決めてください。確定前に検知した中止・切断でも文書を確定しません。すでに作成した出力ファイルは残ることがあります。

接続ファイルには認証トークンが入ります。共有・コミットせず、利用者専用のフォルダーに置いてください。接続はループバックTCPだけを使い、通常のGUI終了でファイルを削除します。同じパスのファイルがあれば起動時に上書きしません。異常終了で残った場合は、元のGUIが終了していることを確認してから削除します。GUIとCLI/MCPは同じソフトの版を使います。相対パスはGUIを起動した場所が基準になるため、入出力には絶対パスを使うと確実です。接続ファイルのスキーマは `schema.get name=connection` で確認できます。

## カタログとSTEPの読込

材料カタログはGUIの「読込レポート → カタログフォルダーを追加…」から指定できます。追加後に部品を読み込むか、「現在のファイルを読み直す」を使います。

STEPの初回読込・曲面の展開・メッシュ生成はRustで処理します。ZMXが参照するSTEPを同じフォルダーに置いて読み込んでください。既定の分割精度は0.02 mmで、元ファイルの単位を自動換算します。単一の閉じたソリッドが対象です。対応する面形式は[機能と対応範囲](FEATURES.md)にあります。

変換結果はデータ保存先の `cad_cache` に保存します。元データ・精度・変換処理の版が変わると再生成します。保存した設計JSONと計算記録はメッシュを含むため、元のSTEPを使わず再計算できます。CADの精度は、分割精度を細かくしたときの交点・受光量・分布の収束で確認してください。

## サンプル

| ファイル | 内容 |
|---|---|
| [sequential_lens.json](../examples/sequential_lens.json) | 450 nmと635 nmの光を両凸レンズへ入射 |
| [nonsequential_slab.json](../examples/nonsequential_slab.json) | 平行平板の透過と多重反射 |
| [integrator_rod.json](../examples/integrator_rod.json) | 1 mm角・長さ30 mmのロッドと全反射 |
| [folded_mirror.json](../examples/folded_mirror.json) | ミラーで光路を90°曲げる系 |
