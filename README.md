# Grab

Grab is a small tool that will cut a part of a file or stdin stream line by
line from optional start to optional end. Limits are given as regular
expressions (extended by [fancy_regex](https://docs.rs/fancy-regex/latest/fancy_regex/)).


## Build

```
cargo build --release
```


## Usage

```
grab --start "^foo" --end "^bar$" input.txt
```
