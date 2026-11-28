#!/usr/bin/env ruby
# frozen_string_literal: true

# Checks the error messages shown after the pieces of Rythme code that are not run.
#
#   ruby tools/messages.rb                        # every page
#   ruby tools/messages.rb content/rythme/*.md    # some pages
#   ruby tools/messages.rb --write …              # rewrite the messages that changed
#
# A ```rythme block followed by a ```text block that holds a message of Rythme
# (`erreur[E001]: …` with its ` --> file.ry:2:1`) is run again, under the file name of
# the message and in the language of the page, with `rythme run`, then `rythme check`
# and `rythme test`: one of them must give the message of the page. The verifier
# (`tools/verifier.rb`) does not look at these blocks, since their code fails on purpose.
# A piece of code that needs another file (`use …`) is not checked.
# Tools: `rythme`, or its path in $RYTHME.

Encoding.default_external = Encoding::UTF_8
Encoding.default_internal = Encoding::UTF_8

require "open3"
require "tmpdir"

RYTHME = ENV.fetch("RYTHME", "rythme")
COMMANDS = %w[run check test].freeze
MESSAGE = /\A\S+\[[EW]\d{3}\]: /
WHERE = /^ *--> (\S+?):\d+:\d+/

Pair = Struct.new(:file, :line, :code, :first, :last, :quoted, :shown)

def unquote(line) = line.sub(/\A>\s?/, "")

# Les blocs ```rythme suivis d'un bloc ```text qui montre un message de Rythme.
def pairs(file)
  lines = File.readlines(file, chomp: true)
  found = []
  code = nil
  i = 0
  while i < lines.size
    m = lines[i].match(/\A(>\s?)?```(\w+)/)
    unless m
      code = nil if code && !unquote(lines[i]).strip.empty?
      i += 1
      next
    end
    first = i + 1
    i += 1
    body = []
    while i < lines.size && unquote(lines[i]) != "```"
      body << unquote(lines[i])
      i += 1
    end
    if m[2] == "rythme"
      code = body.join("\n")
    else
      if m[2] == "text" && code && body.first.to_s.match?(MESSAGE) && body.join("\n").match?(WHERE)
        found << Pair.new(file, first, code, first, i - 1, !m[1].nil?, body)
      end
      code = nil
    end
    i += 1
  end
  [lines, found]
end

def messages(pair)
  name = pair.shown.join("\n")[WHERE, 1]
  lang = pair.file[%r{content/(en|es)/}, 1] || "fr"
  Dir.mktmpdir do |dir|
    File.write(File.join(dir, File.basename(name)), pair.code + "\n")
    COMMANDS.map do |command|
      out, err, = Open3.capture3({ "RYTHME_LANG" => lang, "NO_COLOR" => "1" }, RYTHME, command, File.basename(name), chdir: dir)
      # Un avertissement est suivi de ce que le programme affiche.
      (err.lines + out.lines).map(&:rstrip)
    end
  end
end

# Le message de la page est-il dans ce que Rythme affiche (qui peut en dire plus) ?
# Les grands nombres ne comptent pas : le nombre d'appels imbriqués avant E014 dépend
# de la machine.
def shown?(shown, got)
  same = ->(line) { line.rstrip.gsub(/\d{4,}/, "N") }
  want = shown.map(&same)
  got = got.map(&same)
  (0..got.size - want.size).any? { |k| got[k, want.size] == want }
end

# Ce que Rythme affiche à partir du message de la page (même code), sur autant de
# paragraphes qu'elle en montre : un second message, ou ce que le programme affiche.
def same_message(shown, got)
  code = shown.first[/\[[EW]\d{3}\]/]
  start = got.index { |l| l.match?(MESSAGE) && l.include?(code) }
  return nil unless start

  wanted = shown.join("\n").split(/\n{2,}/).size
  fresh = got[start..].join("\n").strip.split(/\n{2,}/).first(wanted)
  fresh.join("\n\n").split("\n", -1)
end

write = ARGV.delete("--write")
files = ARGV.empty? ? Dir["content/**/*.md"].sort : ARGV
checked = 0
skipped = 0
stale = 0
files.each do |file|
  lines, found = pairs(file)
  # De la fin vers le début : réécrire un bloc ne déplace pas les précédents.
  found.reverse_each do |pair|
    if pair.code.match?(/^use /)
      skipped += 1
      next
    end
    checked += 1
    outputs = messages(pair)
    next if outputs.any? { |got| shown?(pair.shown, got) }

    stale += 1
    fresh = outputs.filter_map { |got| same_message(pair.shown, got) }.first
    puts "✗ #{file}:#{pair.line}: the message changed"
    puts pair.shown.map { |l| "  - #{l}" }
    puts (fresh || outputs.first).map { |l| "  + #{l}" }
    next unless write && fresh

    fresh = fresh.map { |l| l.empty? ? ">" : "> #{l}" } if pair.quoted
    lines[pair.first..pair.last] = fresh
  end
  File.write(file, lines.join("\n") + "\n") if write && found.any?
end
puts "#{checked} messages checked, #{stale} stale, #{skipped} not checked (they use another file)"
exit(stale.zero? ? 0 : 1)
