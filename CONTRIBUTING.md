# Contributing to Özil

Thanks for wanting to help. Bug fixes, features, translations, and documentation are all welcome. Özil is licensed under the [MIT license](LICENSE), and contributions are accepted under the same license. There is no contributor licence agreement (CLA).

## Before you start

For anything larger than a small fix, open an [issue](https://github.com/StariX37/Ozil/issues) first so we can agree on the approach before you spend time on it. For a security problem, do not open a public issue; see [Security](#security) below.

## Making a change

1. Fork this repository and create a branch for your change.
2. Build and test on 64-bit Windows with the MSVC Rust toolchain:
   ```powershell
   .\build.ps1 -Test
   ```
   The tests must pass. See the [README](README.md#building-from-source) for build details, requirements, and the project layout.
3. Keep the change focused, and match the style of the surrounding code.
4. If you add code, text, images, or translations that are not your own, name their source and license in the pull request, and keep existing copyright and license notices intact.
5. Open a pull request using the [pull request template](.github/PULL_REQUEST_TEMPLATE.md) that says what changed and why.

Özil is a modified continuation of [Madify](https://github.com/madriztra/Madify-Source); the [Acknowledgements](README.md#acknowledgements) section of the README and the original copyright notice in [LICENSE](LICENSE) must stay intact in every copy and distribution.

## Translations

Interface text lives in `assets/lang.txt`, one line per string as `id|en|es|zh|ar|vi` (Indonesian, English, Spanish, Chinese, Arabic, Vietnamese). Keep the number of `{}` placeholders the same across all six columns — the tests check this.

## Security

Please do not open a public issue for a security problem. Report it privately to the maintainer through GitHub's private vulnerability reporting on this repository (the **Security** tab) if it is available, or contact the maintainer privately.
