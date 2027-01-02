<p align="center">
    <a href="https://vedic-lang.github.io">
        <img alt="Vedic" src="./assets/vedic-lang.png" width="300"/>
    </a>
    <br>
    <a href="https://vedic-lang.github.io/download">Download</a> ·
    <a href="https://vedic-lang.github.io/">Documentation</a> ·
    <a href="https://vedic-lang.github.io/vedic-ide">Online Ide</a>
    <br><br>
    <i>Loved the tool? Please consider <a href="https://paypal.me/PtPrashantTripathi/10">donating</a> to help it improve!</i>
    <br>
	<a href="https://paypal.me/PtPrashantTripathi">
        <img height='23' src="https://img.shields.io/badge/support-PayPal-blue?logo=PayPal&style=flat-square&label=Donate" alt="Donate"/>
    </a>
	<a href='https://ko-fi.com/PtPrashantTripathi' target='_blank'>
        <img height='23' width="100" src='https://cdn.ko-fi.com/cdn/kofi3.png?v=2' alt='Buy Coffee for PtPrashantTripathi' />
    </a>
    <a href="https://app.fossa.com/projects/git%2Bgithub.com%2Fvedic-lang%2Fvedic?ref=badge_shield" alt="FOSSA Status"><img src="https://app.fossa.com/api/projects/git%2Bgithub.com%2Fvedic-lang%2Fvedic.svg?type=shield"/></a>
    <a href="https://www.bestpractices.dev/projects/19136"><img src="https://www.bestpractices.dev/projects/19136/badge"></a>
	<a href="https://www.buymeacoffee.com/ptprashant09" target="_blank">
        <img src="https://cdn.buymeacoffee.com/buttons/default-orange.png" alt="Buy Me A Coffee" height="23" width="100" style="border-radius:1px" />
    </a>
</p>

## Vedic Programming Language

> Introducing **Vedic** 🎉 - A Sanskrit programming language interpreter written in Rust! 🎉 Designed for simplicity and power, Vedic allows developers to write modern programs in the ancient language of Sanskrit.

## 👨‍💻 Installation

The Vedic CLI is available for macOS, Linux, and Windows.

### Download and install

Visit the [Download page](https://vedic-lang.github.io/download), which offers convenient scripts for downloading and installing the binary.

### Using Homebrew (Linux and macOS):

```bash
brew install vedic
```

### Using Shell (Linux and macOS):

```bash
curl -fsSL https://vedic-lang.github.io/install/install.sh | bash
```

### Install with APT on Debian and Ubuntu

On Debian 13 or Ubuntu 24.04 for amd64 (64-bit Intel or AMD), add the Vedic repository and install the CLI. The source file includes the key APT uses to verify updates.

```sh
curl -fsSLo vedic.sources https://vedic-lang.github.io/apt/vedic.sources
sudo install -m 0644 vedic.sources /etc/apt/sources.list.d/vedic.sources
sudo apt update
sudo apt install vedic
vedic --version
```

[APT repository and signing information](https://vedic-lang.github.io/apt/)

### Install a Vedic library (development CLI)

With Git installed, run `vedic install गणित` from your project to add Ganita to `vedic.toml`. The CLI reads package metadata from the static HTTPS index and uses Git to fetch the approved source commit. Import it in Vedic with:

```vedic
आवाहन "संग्रह:गणित";
वद(वर्ग(७));
```

The ASCII name `ganita` installs the same package. Existing imports such as `आवाहन "pkg:ganita";` still work. Run `vedic install` to restore the exact versions in `vedic.toml` and refresh local alias information for previously installed packages.

Packages are installed once per user. New packages and releases are submitted by pull request to the [Vedic package index](https://github.com/vedic-lang/package-index). See the [import guide](https://vedic-lang.github.io/import) for a two-line example.

## 📖 Documentation

Read the [Vedic language reference](https://vedic-lang.github.io/language-reference) for syntax and semantics, or browse the full [documentation](https://vedic-lang.github.io/).

Format a source file, or recursively format Vedic files in a directory, with the CLI:

```bash
vedic format path/to/file.ved
vedic format path/to/examples
```

Start the interactive REPL with `vedic -r`. Variables and functions stay defined between lines, a runtime error does not end the session, and `#exit` (or `#निर्गम`, or end of input) leaves it:

```bash
$ vedic -r
> मान क = ५;
> वद(क + १);
६
> #exit
```

## 📊 Benchmarks

<p align="center"><a href="https://vedic-lang.github.io/benchmarks"><img alt="Vedic" src="https://github.com/vedic-lang/vedic/blob/main/benchmarks/benchmarks.png" width="600vw"></a></p>

## 🌐 Community

**Join us on Discord**

<p><a href="https://discord.gg/sWCHauhNQ2"><img width="150" src="https://raw.githubusercontent.com/vedic-lang/vedic/main/assets/discord-logo.png"/></a></p>

## 👤 Author

<p><a href="https://github.com/PtPrashantTripathi"><img width="60" src="https://avatars2.githubusercontent.com/u/26687933?s=200&v=4"/></a></p>

[**Pt. Prashant Tripathi**](https://github.com/PtPrashantTripathi)

[Github](https://github.com/PtPrashantTripathi) · [Twitter](https://twitter.com/ptprashant09) · [LinkedIn](https://www.linkedin.com/in/PtPrashantTripathi/)

## 💬 Feedback

Report bugs or request enhancements via [GitHub Issues](https://github.com/vedic-lang/vedic/issues).

Start a conversation on [GitHub Discussions](https://github.com/vedic-lang/vedic/discussions).

## 🤝 Contributing

Contributions, issues and feature requests are welcome!<br />Feel free to check [Contributing Guide](https://github.com/vedic-lang/vedic/blob/main/CONTRIBUTING.md).

## 👍 Show your support

Give a ⭐️ if this project helped you!

## 📝 License

Copyright © 2022 [Pt. Prashant Tripathi](https://github.com/PtPrashantTripathi).<br />
This project is licensed under the [GNU Affero General Public License v3.0 (AGPL-3.0)](./LICENSE).

---

_Developed with ❤️ in India 🇮🇳_

<!-- [![FOSSA Status](https://app.fossa.com/api/projects/git%2Bgithub.com%2Fvedic-lang%2Fvedic.svg?type=large)](https://app.fossa.com/projects/git%2Bgithub.com%2Fvedic-lang%2Fvedic?ref=badge_large) -->
