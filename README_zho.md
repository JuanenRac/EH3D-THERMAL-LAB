<!-- =============================================================================
EH3D-THERMAL-LAB
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_THERMAL_LAB_BANNER.svg" alt="EH3D-THERMAL-LAB banner" width="100%">
</p>

# 🛠️ EH3D-THERMAL-LAB

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | 🇨🇳 <b>中文</b> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D-THERMAL-LAB：第一阶段的热估算：铜走线的发热和简化热网络，每个结果都说明其假设、条件和局限。早期代码。

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Markdown%20%2B%20Python-blue.svg" alt="Markdown and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-182-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.0.8-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**诚实性核对 - 今天真正能运行的内容：** 一个 Rust 库和一个命令行，计算通电铜走线的温升（焦耳热，电阻随温度增大，对流散热），以及串联与并联热阻网络上的温升。结果只有在带有假设、边界条件、材料、不确定度、局限和有效范围时才会被接受；过热或不收敛的情形不给出任何数值。所有这些只用自身测试生成的算例和闭式公式的值运行过；没有与求解器或测量对比。`board` 求解电路板上经算例中所写路径相互加热的热源，列出无人核实的数据，并以八种语言写出报告；层压板的导热系数取自套件的材料数据库，且仅当其数据手册公布时使用。尚不存在：使用仿真域的损耗、与机械几何的耦合，以及与测量的对比。

---

> **安全（safety）与信息安全现状：** 本仓库刚刚起步，不是安全系统（safety）。这里写的任何内容都不能取代机床及其控制器的限位、联锁和急停。

## 📋 速览

| | |
|---|---|
| 版本 | `0.0.8` |
| 成熟度 | 脚手架 |
| 测试 | 182 |
| 技术栈 | Rust, Python 3.10+ |
| 真实硬件 | 尚未在硬件上运行 |

**跳转到：** [概述](#-概述) · [架构](#-架构) · [快速开始](#-快速开始) · [测试](#-测试) · [仓库结构](#-仓库结构) · [相关项目](#-相关项目)

## 🚦 项目状态

每一行是本仓库的一个部分，灯号表示它今天做到了哪一步。内容依据仓库能够展示的证据（测试、构建、运行），而不是计划。

🟢 已完成并验证 · 🟡 可用，有已知限制 · 🟠 部分完成或尚未验证 · 🔴 未完成或不可用

| 领域 | 状态 | 在这里的含义 |
|---|---|---|
| 仓库检查 | 🟡 | 仓库检查、图片检查以及基础部分的 68 个测试都在 CI 中运行并通过。 |
| 测试 | 🟡 | Rust 代码的 114 个测试和基础部分的 68 个测试在计算机上通过。它们只使用测试自己生成的算例和闭式公式的值，以及布置在走线上的模拟热电偶（偏移、噪声、漂移、丢读数、卡死或饱和的传感器）和在模型拒绝处结束的电流斜坡。 |
| 真实硬件 | 🟠 | 没有在任何机床或电路板上运行过：这里没有任何内容在硬件上试过。 |
| 计划的功能 | 🟠 | 已编写：走线的焦耳发热、串联与并联网络、缺少条件就不存在的结果，以及对超出范围或不收敛情形的拒绝。未编写：仿真域的热源、机械工具的几何，以及与测量的对比。 |
| 需求 | 🟠 | 在 34 项需求中，28 项已实现，3 项处于原型阶段，3 项仅为计划；没有一项已验证，所有内容都只用测试生成的数据运行过。 |

## 🎯 概述

* **已有内容：** 一个无窗口的库和命令行，计算走线的发热（`trace`）、热网络上的温升（`network`），并检查结果是否带有全部条件（`check`）。`board` 计算电路板上相互加热的热源温度，并以八种语言写出报告（`--report --lang`）。**计划中：** 仿真域的热源、与几何的耦合以及与测量的对比。

## 🧩 在 EH3D 中的角色

EH3D-THERMAL-LAB 是 EH3D Fabrication Suite 的 PHOENIX 系列的一部分。它将做什么、暂时不做什么、需求以及与其他仓库的关系都写在 `docs/` 文件夹中。

## 🏛️ 架构

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-THERMAL-LAB 的架构：谁在使用、包含什么、依赖什么" width="100%">
</p>

本仓库各部分如何协作：谁在使用它、它包含什么、它依赖什么。图片由 `docs/architecture.json` 绘制，并与代码核对。

## 🚀 快速开始

检查需要 Python 3.10 或更高版本，代码需要 Rust 工具链。必须把仓库 EH3D-COMMON 克隆到本仓库旁边：共享的 crate 通过路径从那里引用。

```bash
cargo build --release
cargo test
cargo run -- trace <case.json>
python -I tools/ci_validate.py
python -I tools/make_architecture.py --check
python -I tools/make_structure.py --check --readmes
python -I -m unittest discover -s tools -p "test_*.py"
```

## 🧪 测试

代码有 114 个测试（`cargo test`），基础部分有 68 个（`python -I -m unittest discover -s tools -p "test_*.py"`）；全部在计算机上通过。CI 运行仓库检查、图片检查、基础部分的测试，并对 Rust 代码在 Linux 和 Windows 上运行格式检查、把警告当作错误的 clippy 以及测试。

## 🏗️ 构建与发布

版本号位于 `VERSION` 文件和 `eh3d.project.json`，每个版本在 [CHANGELOG.md](CHANGELOG.md) 中都有条目。`cargo build --release` 构建库和 `eh3d-thermal-lab` 程序；版本发布在 GitHub 上。

## 📂 仓库结构

<p align="center">
  <img src="images/repository-structure.svg" alt="EH3D-THERMAL-LAB 的仓库结构" width="100%">
</p>

<details>
<summary>目录树的文本版</summary>

```text
EH3D-THERMAL-LAB/
├── docs/
│   ├── architecture.json structure.json         两张图的数据
│   ├── SCOPE.md REQUIREMENTS.md                 范围，以及带有各项测试的需求登记表
│   ├── DEPENDENCIES.md THREAT_MODEL.md          与其他仓库的关系和威胁模型
│   ├── DECISIONS.md STATUS.md                   适用的决策和如实的状态
│   ├── NOT_YET.md RULES.md                      留待以后的想法和编写代码的规则
│   └── adr/                                     已接受的决策记录
├── AGENTS.md                                    修改仓库的人需遵守的规则
├── src/                                         库和命令行
├── examples/                                    电路板示例
├── tests/                                       保持需求登记表真实的测试
├── Cargo.toml Cargo.lock deny.toml              Rust 包与依赖策略
├── rust-toolchain.toml                          固定的 Rust 工具链
├── tools/                                       仓库检查、其测试以及图片工具
├── images/                                      横幅图以及架构和仓库结构图片
├── .github/                                     CI 与仪表板工作流、Issue 和 PR 模板
├── eh3d.project.json                            清单：版本、角色、成熟度和构建命令
├── VERSION                                      仓库的版本
├── CHANGELOG.md                                 每个版本的变更
├── SECURITY.md SUPPORT.md                       如何报告漏洞及在哪里提问
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   参与贡献、行为准则和许可证
```

</details>

## 🗺️ 路线图与已知限制

**目前已知的限制**

* 早期代码：每个结果都是未与求解器或测量对比的估算，其不确定度是设置中的临时值。

**下一步**

* 等待本项目所依赖的契约被接受（见 `docs/DEPENDENCIES.md`），然后编写带测试的第一个版本，并用真实结果替换状态行。

## 🌍 语言

README 和文本提供英语、西班牙语、法语、意大利语、德语、汉语、日语和欧洲葡萄牙语版本。

## 🔗 相关项目

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS)：套件地图、架构、约定和共享检查
* 计划中的关系，尚未构建（EH3D-PHOENIX-PCB, EH3D-PHOENIX-CAD, EH3D-COMMON, EH3D-LAB-BRIDGE, EH3D-COMPONENT-INTELLIGENCE）：见 [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)

## 📚 文档

* [套件的约定](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [变更日志](CHANGELOG.md)
* [范围](docs/SCOPE.md)： 程序的用途、不做什么，以及永远不由它决定的事。
* [需求](docs/REQUIREMENTS.md)： 功能登记表、每项的状态以及证明它的测试。
* [状态](docs/STATUS.md)： 已有的、缺少的和仍未决定的。
* [暂不包含](docs/NOT_YET.md)： 本版本暂不包含的好想法。
* [修改仓库的规则](AGENTS.md)： 修改本仓库的人需要遵守的规则。

## 🤝 参与贡献与社区

* 提交 pull request 之前运行 `python -I tools/ci_validate.py` 和基础部分的测试：必须全部通过。见 [CONTRIBUTING.md](CONTRIBUTING.md) 和[行为准则](CODE_OF_CONDUCT.md)。
* README 有八种语言：修改文字时要同步修改全部八个文件，两张图片由 `tools/make_architecture.py` 和 `tools/make_structure.py` 根据 `docs/architecture.json` 和 `docs/structure.json` 绘制。
* 请私下报告漏洞：[SECURITY.md](SECURITY.md)。问题、想法和报告：electrohobby3d@gmail.com（[SUPPORT.md](SUPPORT.md)）。

## 👤 作者

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 许可证

软件：GPL-3.0-or-later。见 [LICENSE](LICENSE)。套件的硬件设计使用 CERN OHL-S。
