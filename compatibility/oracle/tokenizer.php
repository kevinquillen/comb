<?php
declare(strict_types=1);

use PHP_CodeSniffer\Config;
use PHP_CodeSniffer\Exceptions\TokenizerException;
use PHP_CodeSniffer\Tokenizers\PHP;
use PHP_CodeSniffer\Util\IgnoreList;
use PHP_CodeSniffer\Util\Tokens;

/** Preserve scalar types, binary strings, array order and integer/string keys. */
function tokenValue(mixed $value, int $depth = 0): array
{
    if ($depth > 128) { throw new RuntimeException('Tokenizer metadata depth exceeded'); }
    if ($value === null) { return ['kind' => 'null']; }
    if (is_bool($value)) { return ['kind' => 'bool', 'value' => $value]; }
    if (is_int($value)) { return ['kind' => 'int', 'value' => $value]; }
    if (is_string($value)) { return ['kind' => 'bytes', 'hex' => bin2hex($value)]; }
    if (is_array($value)) {
        $entries = [];
        foreach ($value as $key => $item) {
            $entries[] = [tokenValue($key, $depth + 1), tokenValue($item, $depth + 1)];
        }
        return ['kind' => 'array', 'entries' => $entries];
    }
    if (is_object($value) && get_class($value) === IgnoreList::class) {
        $property = new ReflectionProperty(IgnoreList::class, 'data');
        return ['kind' => 'object', 'class' => IgnoreList::class,
            'value' => tokenValue($property->getValue($value), $depth + 1)];
    }
    throw new RuntimeException('Unreviewed tokenizer metadata type');
}

/** Derived offsets use original content when PHPCS expands tabs; fields stay intact. */
function tokenStage(array $tokens, string $source): array
{
    $output = [];
    $raw = '';
    foreach ($tokens as $index => $token) {
        $fields = [];
        foreach ($token as $name => $value) {
            $fields[] = ['name' => $name, 'value' => tokenValue($value)];
        }
        $original = $token['orig_content'] ?? $token['content'];
        $start = strlen($raw);
        $raw .= $original;
        $output[] = ['index' => $index, 'raw_start' => $start, 'raw_end' => strlen($raw), 'fields' => $fields];
    }
    return ['tokens' => $output, 'reconstruction_hex' => bin2hex($raw), 'reconstructs_source' => $raw === $source];
}

/** Tokenize source as data through the unchanged lexical and full PHPCS APIs. */
function observeTokens(string $input, string $mode): void
{
    if (!in_array($mode, ['phpcs', 'phpcbf'], true)) { throw new RuntimeException('Invalid tokenizer mode'); }
    define('PHP_CODESNIFFER_VERBOSITY', 0);
    define('PHP_CODESNIFFER_CBF', $mode === 'phpcbf');
    require '/work/.upstream/PHP_CodeSniffer/autoload.php';
    new Tokens();
    $results = [];
    foreach (json_decode(file_get_contents($input), true, flags: JSON_THROW_ON_ERROR) as $case) {
        $source = hex2bin($case['source_hex']);
        $eol = hex2bin($case['eol_hex']);
        if ($source === false || $eol === false) { throw new RuntimeException('Invalid source bytes'); }
        $config = (new ReflectionClass(Config::class))->newInstanceWithoutConstructor();
        $config->setSettings(['annotations' => true, 'encoding' => 'utf-8', 'tabWidth' => $case['tab_width']]);
        try {
            $lexical = new PHP($source, null, $eol);
            $mapped = new PHP($source, $config, $eol);
            $outcome = ['status' => 'tokens', 'lexical' => tokenStage($lexical->getTokens(), $source),
                'mapped' => tokenStage($mapped->getTokens(), $source),
                'auxiliary' => tokenValue(['scopeOpeners' => $mapped->scopeOpeners,
                    'endScopeTokens' => $mapped->endScopeTokens, 'knownLengths' => $mapped->knownLengths,
                    'ignoredLines' => $mapped->ignoredLines])];
        } catch (TokenizerException $error) {
            $outcome = ['status' => 'tokenizer_error', 'class' => get_class($error), 'message_hex' => bin2hex($error->getMessage())];
        }
        $results[] = ['id' => $case['id'], 'source_hex' => bin2hex($source), 'outcome' => $outcome];
    }
    if (file_exists('/tmp/comb-tokenizer-must-not-run')) {
        throw new RuntimeException('Tokenizer source executed unexpectedly');
    }
    echo json_encode(['short_open_tag' => ini_get('short_open_tag'), 'observations' => $results], JSON_PRETTY_PRINT | JSON_THROW_ON_ERROR), "\n";
}

observeTokens($argv[1], $argv[2]);
