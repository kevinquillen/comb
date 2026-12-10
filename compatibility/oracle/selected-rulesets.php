<?php
declare(strict_types=1);

use PHP_CodeSniffer\Config;
use PHP_CodeSniffer\Ruleset;
use PHP_CodeSniffer\Runner;
use PHP_CodeSniffer\Util\Common;
use PHP_CodeSniffer\Util\Standards;

/** Retain the real constructor's state exactly at the registration boundary. */
final class SelectedRulesetCapture extends RuntimeException
{
    public function __construct(public Ruleset $ruleset, public array $files, public array $restrictions, public array $exclusions)
    {
        parent::__construct('Stopped before sniff registration');
    }
}

/** Execute upstream construction and traversal, never registration or sniff loading. */
final class SelectedRulesetProbe extends Ruleset
{
    public function registerSniffs(array $files, array $restrictions, array $exclusions)
    {
        throw new SelectedRulesetCapture($this, $files, $restrictions, $exclusions);
    }
}

/** Confine every selected target before the real constructor reads XML. */
function captureSelectedRulesets(Config $config, string $base): SelectedRulesetCapture
{
    $invalid = false;
    foreach ($config->standards as $standard) {
        if (str_contains($standard, ':') || str_contains($standard, '\\') || str_contains($standard, "\0") || str_starts_with($standard, '~/') || in_array('..', explode('/', $standard), true)) {
            throw new RuntimeException('Unsafe selected standard');
        }
        if (str_starts_with($standard, '/') && $standard !== $base && !str_starts_with($standard, $base . '/')) { throw new RuntimeException('Absolute selected standard leaves fixture'); }
        $path = Standards::getInstalledStandardPath($standard) ?? Common::realpath($standard);
        if ($path !== false && $path !== $base && !str_starts_with($path, $base . '/')) {
            throw new RuntimeException('Selected standard leaves fixture');
        }
        $invalid = $invalid || !Standards::isInstalledStandard($standard);
    }
    if ($invalid) {
        $runner = new Runner();
        $runner->config = $config;
        $runner->init();
        throw new RuntimeException('Runner did not reject invalid standard');
    }
    try {
        new SelectedRulesetProbe($config);
    } catch (SelectedRulesetCapture $capture) {
        return $capture;
    }
    throw new RuntimeException('Constructor did not reach registration boundary');
}
