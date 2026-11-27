<?php
// whp's test plugin written in plain PHP: what a page of tests/plugin/pages gives with the
// plugin compiled in, its twin gives on PHP's own binary. Each function and method counts its
// arguments as a built-in does, then hands them to its typed twin in WhpTest\Inner, called from
// the file that sets the calling page's mode (plugin.php or plugin_strict.php).
namespace WhpTest;

const ANSWER = 42;
const VERSION = '0.1.0';

function greet(...$a) { return Twin\call('greet', 1, 2, $a); }
function shout(...$a) { return Twin\call('shout', 1, 1, $a); }
function kinds(...$a) { return Twin\call('kinds', 3, 4, $a); }
function tally(...$a) { return Twin\call('tally', 1, 1, $a); }
function fail(...$a) { return Twin\call('fail', 1, 1, $a); }
function nap(...$a) { return Twin\call('nap', 1, 2, $a); }
function live(...$a) { return Twin\call('live', 0, 0, $a); }
function warn(...$a) { return Twin\call('warn', 1, 1, $a); }

class Counter {
    private static array $state = [];
    public static int $live = 0;

    public function __construct(...$a) {
        self::$state[spl_object_id($this)] = Twin\call('counter_new', 0, 1, $a);
        self::$live++;
    }
    public function add(...$a) {
        $id = spl_object_id($this);
        self::$state[$id] += Twin\call('counter_add', 0, 1, $a);
        return self::$state[$id];
    }
    public function value(...$a) {
        Twin\call('counter_value', 0, 0, $a);
        return self::$state[spl_object_id($this)];
    }
    public function split(...$a) {
        Twin\call('counter_split', 0, 0, $a);
        $c = new Counter();
        self::$state[spl_object_id($c)] = self::$state[spl_object_id($this)];
        return $c;
    }
    public function __clone() {
        throw new \Error('Trying to clone an uncloneable object of class WhpTest\Counter');
    }
    public function __destruct() {
        $id = spl_object_id($this);
        if (!array_key_exists($id, self::$state)) {
            return;
        }
        $n = self::$state[$id];
        unset(self::$state[$id]);
        self::$live--;
        echo "Counter at $n goes\n";
    }
}

namespace WhpTest\Inner;

function greet(string $name, int $times = 1) {
    if ($times < 1) {
        throw new \ValueError('WhpTest\greet(): Argument #2 ($times) must be greater than 0');
    }
    return implode(' ', array_fill(0, $times, "Hello, $name!"));
}
function shout(string $text) { echo strtoupper($text); return strlen($text); }
function kinds(int $i, float $f, bool $b, ?string $s = null) { return [$i, $f, $b, $s]; }
function tally(array $words) {
    $out = [];
    foreach ($words as $w) {
        if (!is_string($w) && !is_int($w)) {
            throw new \ValueError('WhpTest\tally(): Argument #1 ($words) must hold only strings and ints');
        }
        $out[$w] = ($out[$w] ?? 0) + 1;
    }
    return $out;
}
function fail(string $message) { throw new \RuntimeException($message, 7); }
function nap(int $ms, ?string $fail = null) {
    if ($ms < 0) {
        throw new \ValueError('WhpTest\nap(): Argument #1 ($ms) must be greater than or equal to 0');
    }
    usleep($ms * 1000);
    if ($fail !== null) {
        throw new \RuntimeException($fail);
    }
    return $ms;
}
function live() { return \WhpTest\Counter::$live; }
function warn(string $message) { trigger_error("WhpTest\\warn(): $message", E_USER_WARNING); return true; }
function counter_new(int $start = 0) { return $start; }
function counter_add(int $by = 1) { return $by; }
function counter_value() { return null; }
function counter_split() { return null; }

namespace WhpTest\Twin;

/// What a built-in's messages call each of the twins.
const SHOWN = [
    'counter_new' => 'Counter::__construct',
    'counter_add' => 'Counter::add',
    'counter_value' => 'Counter::value',
    'counter_split' => 'Counter::split',
];

/// The count check a built-in makes before it runs.
function counted(string $f, int $min, int $max, array $a) {
    $n = count($a);
    if ($n >= $min && $n <= $max) {
        return;
    }
    $how = $min === $max ? 'exactly' : ($n < $min ? 'at least' : 'at most');
    $k = $n < $min ? $min : $max;
    $s = $k === 1 ? '' : 's';
    throw new \ArgumentCountError(shown($f) . "() expects $how $k argument$s, $n given");
}

function shown(string $f) { return 'WhpTest\\' . (SHOWN[$f] ?? $f); }

/// A user function's TypeError as a built-in's says it: its own name, and no caller.
function retyped(\TypeError $e, string $f) {
    $m = $e->getMessage();
    $m = str_replace('WhpTest\\Inner\\' . $f . '()', shown($f) . '()', $m);
    $at = strpos($m, ', called in ');
    return new \TypeError($at === false ? $m : substr($m, 0, $at));
}
