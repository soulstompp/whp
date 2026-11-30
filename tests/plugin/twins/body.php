<?php
// whp's test plugin written in plain PHP: what a page of tests/plugin/pages gives with the
// plugin compiled in, its twin gives on PHP's own binary. Each function and method lays out its
// arguments by position and by name and counts them as a built-in does, then hands them to its
// typed twin in WhpTest\Inner, called from the file that sets the calling page's mode
// (plugin.php or plugin_strict.php). What the plugin throws is placed where the page made the
// call, as a built-in's throwable is.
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
function oops(...$a) {
    [$message, $code] = Twin\call('oops', 1, 2, $a);
    $e = new Oops($message);
    if ($code !== null) {
        Twin\set($e, \Exception::class, 'code', $code);
    }
    throw Twin\placed($e);
}

class Counter {
    private static array $state = [];
    public static int $live = 0;

    public function __construct(...$a) {
        self::$state[spl_object_id($this)] = Twin\call('counter_new', 0, 1, $a);
        self::$live++;
    }
    public function add(...$a) {
        $by = Twin\call('counter_add', 0, 1, $a);
        $id = $this->made();
        self::$state[$id] += $by;
        return self::$state[$id];
    }
    public function value(...$a) {
        Twin\call('counter_value', 0, 0, $a);
        return self::$state[$this->made()];
    }
    public function split(...$a) {
        Twin\call('counter_split', 0, 0, $a);
        $id = $this->made();
        $c = new Counter();
        self::$state[spl_object_id($c)] = self::$state[$id];
        return $c;
    }
    private function made() {
        $id = spl_object_id($this);
        if (!array_key_exists($id, self::$state)) {
            throw Twin\placed(new \Error(get_class($this) . ' object is uninitialized'));
        }
        return $id;
    }
    public function __clone() {
        throw new \Error('Trying to clone an uncloneable object of class ' . get_class($this));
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

class Bag implements \IteratorAggregate, \Countable {
    const LIMIT = 3;
    const KIND = 'bag';
    public readonly string $name;
    public ?string $note = null;

    public function __construct(...$a) {
        Twin\call('bag_new', 0, 0, $a);
        Twin\Store::$bags[spl_object_id($this)] = [];
    }
    public function add(...$a) {
        $item = Twin\call('bag_add', 1, 1, $a);
        $id = spl_object_id($this);
        if (count(Twin\Store::$bags[$id]) >= self::LIMIT) {
            throw Twin\full($item);
        }
        Twin\Store::$bags[$id][] = $item;
        return count(Twin\Store::$bags[$id]);
    }
    public function getIterator(...$a): \Iterator {
        Twin\call('bag_iter', 0, 0, $a);
        $it = new BagIterator();
        Twin\Store::$iters[spl_object_id($it)] = [Twin\Store::$bags[spl_object_id($this)], 0];
        return $it;
    }
    public function count(...$a): int {
        Twin\call('bag_count', 0, 0, $a);
        return count(Twin\Store::$bags[spl_object_id($this)]);
    }
    public function __toString(): string {
        return 'bag(' . count(Twin\Store::$bags[spl_object_id($this)]) . ')';
    }
    public static function of(...$a) {
        [$name, $items] = Twin\call('bag_of', 1, 2, $a);
        $list = [];
        foreach ($items ?? [] as $v) {
            if (!is_string($v)) {
                throw Twin\placed(new \ValueError('WhpTest\Bag::of(): Argument #2 ($items) must hold only strings'));
            }
            if (count($list) >= self::LIMIT) {
                throw Twin\full($v);
            }
            $list[] = $v;
        }
        $b = new Bag();
        Twin\Store::$bags[spl_object_id($b)] = $list;
        $b->name = $name;
        return $b;
    }
    public function __clone() {
        throw new \Error('Trying to clone an uncloneable object of class ' . get_class($this));
    }
    public function __destruct() {
        unset(Twin\Store::$bags[spl_object_id($this)]);
    }
}

final class BagIterator implements \Iterator {
    public function current(...$a): mixed {
        Twin\call('it_current', 0, 0, $a);
        [$items, $at] = Twin\Store::$iters[spl_object_id($this)];
        return $items[$at] ?? null;
    }
    public function key(...$a): mixed {
        Twin\call('it_key', 0, 0, $a);
        [$items, $at] = Twin\Store::$iters[spl_object_id($this)];
        return $at < count($items) ? $at : null;
    }
    public function next(...$a): void {
        Twin\call('it_next', 0, 0, $a);
        Twin\Store::$iters[spl_object_id($this)][1]++;
    }
    public function valid(...$a): bool {
        Twin\call('it_valid', 0, 0, $a);
        [$items, $at] = Twin\Store::$iters[spl_object_id($this)];
        return $at < count($items);
    }
    public function rewind(...$a): void {
        Twin\call('it_rewind', 0, 0, $a);
        Twin\Store::$iters[spl_object_id($this)][1] = 0;
    }
    public function __clone() {
        throw new \Error('Trying to clone an uncloneable object of class ' . get_class($this));
    }
    public function __destruct() {
        unset(Twin\Store::$iters[spl_object_id($this)]);
    }
}

class Oops extends \RuntimeException {
    public ?array $detail = null;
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
function oops(string $message, ?string $code = null) { return [$message, $code]; }
function counter_new(int $start = 0) { return $start; }
function counter_add(int $by = 1) { return $by; }
function counter_value() { return null; }
function counter_split() { return null; }
function bag_new() { return null; }
function bag_add(string $item) { return $item; }
function bag_iter() { return null; }
function bag_count() { return null; }
function bag_of(string $name, ?array $items = null) { return [$name, $items]; }
function it_current() { return null; }
function it_key() { return null; }
function it_next() { return null; }
function it_valid() { return null; }
function it_rewind() { return null; }

namespace WhpTest\Twin;

/// The bags' strings, and each iterator's strings and place, by the object's id.
class Store {
    public static array $bags = [];
    public static array $iters = [];
}

/// What a built-in's messages call each of the twins.
const SHOWN = [
    'counter_new' => 'Counter::__construct',
    'counter_add' => 'Counter::add',
    'counter_value' => 'Counter::value',
    'counter_split' => 'Counter::split',
    'bag_new' => 'Bag::__construct',
    'bag_add' => 'Bag::add',
    'bag_iter' => 'Bag::getIterator',
    'bag_count' => 'Bag::count',
    'bag_of' => 'Bag::of',
    'it_current' => 'BagIterator::current',
    'it_key' => 'BagIterator::key',
    'it_next' => 'BagIterator::next',
    'it_valid' => 'BagIterator::valid',
    'it_rewind' => 'BagIterator::rewind',
];

/// Each twin's parameters by name, in order, as the plugin declares them.
const PARAMS = [
    'greet' => ['name', 'times'],
    'shout' => ['text'],
    'kinds' => ['i', 'f', 'b', 's'],
    'tally' => ['words'],
    'fail' => ['message'],
    'nap' => ['ms', 'fail'],
    'live' => [],
    'warn' => ['message'],
    'oops' => ['message', 'code'],
    'counter_new' => ['start'],
    'counter_add' => ['by'],
    'counter_value' => [],
    'counter_split' => [],
    'bag_new' => [],
    'bag_add' => ['item'],
    'bag_iter' => [],
    'bag_count' => [],
    'bag_of' => ['name', 'items'],
    'it_current' => [],
    'it_key' => [],
    'it_next' => [],
    'it_valid' => [],
    'it_rewind' => [],
];

/// A built-in's arguments laid out before it runs: each by its position or by its name, a name
/// it does not have or one given twice thrown for, a required parameter passed nothing thrown
/// for, then their count checked. What the typed twin is given: those by position, then those by
/// name.
function prepared(string $f, int $min, int $max, array $a) {
    $names = PARAMS[$f];
    $at = [];
    foreach ($a as $k => $v) {
        if (is_int($k)) {
            $at[$k] = $v;
            continue;
        }
        $p = array_search($k, $names, true);
        if ($p === false) {
            throw placed(new \Error("Unknown named parameter \$$k"));
        }
        if (array_key_exists($p, $at)) {
            throw placed(new \Error("Named parameter \$$k overwrites previous argument"));
        }
        $at[$p] = $v;
    }
    $n = $at ? max(array_keys($at)) + 1 : 0;
    for ($i = 0; $i < $n && $i < $min; $i++) {
        if (!array_key_exists($i, $at)) {
            throw placed(new \ArgumentCountError(shown($f) . '(): Argument #' . ($i + 1) . " (\${$names[$i]}) not passed"));
        }
    }
    counted($f, $min, $max, $n);
    $out = [];
    $named = false;
    for ($i = 0; $i < $n; $i++) {
        if (!array_key_exists($i, $at)) {
            $named = true;
            continue;
        }
        if ($named) {
            $out[$names[$i]] = $at[$i];
        } else {
            $out[] = $at[$i];
        }
    }
    return $out;
}

/// The count check a built-in makes before it runs.
function counted(string $f, int $min, int $max, int $n) {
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

/// Property `$name` of throwable `$e`, declared by `$class`, given `$value`.
function set(\Throwable $e, string $class, string $name, $value) {
    (new \ReflectionProperty($class, $name))->setValue($e, $value);
}

/// Throwable `$e` placed where the page called the plugin: its file, its line and its trace those
/// of the call, as a built-in's throwable is, the twin's own calls left out.
function placed(\Throwable $e) {
    $frames = debug_backtrace(0);
    $mine = [__DIR__ . '/body.php', __DIR__ . '/plugin.php', __DIR__ . '/plugin_strict.php'];
    $k = 0;
    while ($k < count($frames) && in_array($frames[$k]['file'] ?? '', $mine, true)) {
        $k++;
    }
    $root = $e instanceof \Exception ? \Exception::class : \Error::class;
    set($e, $root, 'file', $frames[$k]['file']);
    set($e, $root, 'line', $frames[$k]['line']);
    set($e, $root, 'trace', array_slice($frames, $k));
    return $e;
}

/// What the bag meets full: an Oops with code FULL and, as its detail, the limit and the string
/// that did not fit.
function full(string $item) {
    $e = new \WhpTest\Oops('the bag is full');
    set($e, \Exception::class, 'code', 'FULL');
    $e->detail = [\WhpTest\Bag::LIMIT, $item];
    return placed($e);
}
