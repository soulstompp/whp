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

// whp_test_more's constants and its method countItems are written here, on the class they are
// added to; the method answers through __call, as an added method is not the class's own.
class Shelf {
    const WIDE = 2;
    const OLD = 1;
    const TALL_LIMIT = 9;
    const OLD_LIMIT = 4;
    public static int $made = 0;
    public static ?string $label = null;
    public static $note;

    public function __construct(...$a) {
        Twin\call('shelf_new', 0, 0, $a);
        Twin\Store::$shelves[spl_object_id($this)] = [];
    }
    public function put(string $item): int {
        $id = $this->shelved();
        Twin\Store::$shelves[$id][] = $item;
        return count(Twin\Store::$shelves[$id]);
    }
    public function items(): array {
        return Twin\Store::$shelves[$this->shelved()];
    }
    public function kind() {
        $this->shelved();
        return 'shelf';
    }
    public static function open(string $kind): static {
        $called = static::class;
        $tall = $kind === 'tall';
        if (is_a($called, TallShelf::class, true)) {
            if (!$tall) {
                throw Twin\placed(new \RuntimeException("$called::open() opens only tall shelves"));
            }
            return Twin\bare($called);
        }
        if ($tall && $called === Shelf::class) {
            return Twin\bare(TallShelf::class);
        }
        if ($tall) {
            throw Twin\placed(new \RuntimeException("$called::open() cannot open a tall shelf, either call WhpTest\\TallShelf::open() or WhpTest\\Shelf::open() instead"));
        }
        return Twin\bare($called);
    }
    public function __call($name, $a) {
        if (strtolower($name) === 'countitems') {
            Twin\call('shelf_count', 0, 0, $a);
            return count(Twin\Store::$shelves[$this->shelved()]);
        }
        throw Twin\placed(new \Error('Call to undefined method ' . get_class($this) . '::' . $name . '()'));
    }
    protected function shelved() {
        $id = spl_object_id($this);
        if (!array_key_exists($id, Twin\Store::$shelves)) {
            throw Twin\placed(new \Error(get_class($this) . ' object is uninitialized'));
        }
        return $id;
    }
    public function __clone() {
        throw new \Error('Trying to clone an uncloneable object of class ' . get_class($this));
    }
    public function __destruct() {
        unset(Twin\Store::$shelves[spl_object_id($this)]);
    }
}

class TallShelf extends Shelf {
    public function height(): int {
        return count(Twin\Store::$shelves[$this->shelved()]) + 1;
    }
}

// Holder keeps the variable it watches by reference in Twin\Store::$kept, by its id.
class Holder {
    const PAD = 3;
    public static int $made = 0;

    public function __construct(...$a) {
        Twin\call('holder_new', 0, 0, $a);
    }
    public function swap(&$a = null, &$b = null) {
        $t = $a;
        $a = $b;
        $b = $t;
        return true;
    }
    public function sum(int|float ...$n) {
        $s = 0;
        foreach ($n as $x) {
            $s += $x;
        }
        return $s;
    }
    public function label(...$a) {
        [$x, $width] = Twin\call('holder_label', 1, 2, $a);
        return (is_int($x) ? 'int ' : 'string ') . str_pad((string) $x, $width, '.');
    }
    public function take(...$a) {
        $c = Twin\call('holder_take', 1, 1, $a);
        return [get_class($c), $c->value()];
    }
    public function watch(&$var = null) {
        Twin\Store::$kept[spl_object_id($this)] = &$var;
        return true;
    }
    public function read() {
        $id = spl_object_id($this);
        return array_key_exists($id, Twin\Store::$kept) ? Twin\Store::$kept[$id] : null;
    }
    public function write($value) {
        $id = spl_object_id($this);
        if (!array_key_exists($id, Twin\Store::$kept)) {
            return false;
        }
        Twin\Store::$kept[$id] = $value;
        return true;
    }
    public function forget() {
        unset(Twin\Store::$kept[spl_object_id($this)]);
    }
    public static function tally(int $by = 1) {
        static::$made += $by;
        return static::$made;
    }
    public static function make(string $class, array $args = [], array $props = [], bool $late = false) {
        $o = $class === 'stdClass' ? new \stdClass() : unserialize('O:' . strlen($class) . ':"' . $class . '":0:{}');
        $ctor = method_exists($o, '__construct');
        if ($late && $ctor) {
            $o->__construct(...$args);
        }
        foreach ($props as $k => $v) {
            if ($o instanceof \stdClass) {
                $o->$k = $v;
            } else {
                (new \ReflectionProperty($class, $k))->setValue($o, $v);
            }
        }
        if (!$late && $ctor) {
            $o->__construct(...$args);
        }
        return $o;
    }
    public function __clone() {
        throw new \Error('Trying to clone an uncloneable object of class ' . get_class($this));
    }
    public function __destruct() {
        unset(Twin\Store::$kept[spl_object_id($this)]);
    }
}

class Slow {
    public function __construct(...$a) {
        $ms = Twin\call('slow_new', 1, 1, $a);
        if ($ms < 0) {
            throw Twin\placed(new \ValueError('WhpTest\Slow::__construct(): Argument #1 ($ms) must be greater than or equal to 0'));
        }
        usleep($ms * 1000);
        Twin\Store::$slow[spl_object_id($this)] = $ms;
    }
    public function waited() {
        return Twin\Store::$slow[spl_object_id($this)];
    }
    public function __clone() {
        throw new \Error('Trying to clone an uncloneable object of class ' . get_class($this));
    }
    public function __destruct() {
        unset(Twin\Store::$slow[spl_object_id($this)]);
    }
}

// Ticks' iterator stands on its first value once it is made, and cannot be rewound once it has
// moved, as PHP's InternalIterator.
class Ticks implements \IteratorAggregate {
    public function __construct(...$a) {
        Twin\Store::$ticks[spl_object_id($this)] = [Twin\call('ticks_new', 1, 1, $a), 0];
    }
    public function tick() {
        $id = spl_object_id($this);
        [$n, $at] = Twin\Store::$ticks[$id];
        if ($at >= $n) {
            return null;
        }
        Twin\Store::$ticks[$id][1]++;
        return $at * 10;
    }
    public function getIterator(): \Iterator {
        return new TicksIterator($this);
    }
    public function left() {
        [$n, $at] = Twin\Store::$ticks[spl_object_id($this)];
        return $n - $at;
    }
    public function __clone() {
        throw new \Error('Trying to clone an uncloneable object of class ' . get_class($this));
    }
    public function __destruct() {
        unset(Twin\Store::$ticks[spl_object_id($this)]);
    }
}

final class TicksIterator implements \Iterator {
    private $key = 0;
    private $moved = false;
    private $current;
    private $valid;
    public function __construct(private Ticks $over) {
        $this->current = $over->tick();
        $this->valid = $this->current !== null;
    }
    public function current(): mixed { return $this->valid ? $this->current : null; }
    public function key(): mixed { return $this->valid ? $this->key : null; }
    public function next(): void {
        $this->moved = true;
        if (!$this->valid) {
            return;
        }
        $this->current = null;
        $this->current = $this->over->tick();
        if ($this->current === null) {
            $this->valid = false;
        } else {
            $this->key++;
        }
    }
    public function valid(): bool { return $this->valid; }
    public function rewind(): void {
        if ($this->moved) {
            throw new \Error('Iterator does not support rewinding');
        }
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
function shelf_new() { return null; }
function shelf_count() { return null; }
function holder_new() { return null; }
function holder_label(string|int $x, int $width = 3) { return [$x, $width]; }
function holder_take(\WhpTest\Counter $c) { return $c; }
function slow_new(int $ms) { return $ms; }
function ticks_new(int $n) { return $n; }

namespace WhpTest\Twin;

/// The bags' strings, each iterator's strings and place, and the shelves' strings, by the
/// object's id.
class Store {
    public static array $bags = [];
    public static array $iters = [];
    public static array $shelves = [];
    public static array $kept = [];
    public static array $slow = [];
    public static array $ticks = [];
}

/// A new object of class `$class`, a shelf, its constructor not run, as `Shelf::open` gives it.
function bare(string $class) {
    $o = unserialize('O:' . strlen($class) . ':"' . $class . '":0:{}');
    Store::$shelves[spl_object_id($o)] = [];
    return $o;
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
    'shelf_new' => 'Shelf::__construct',
    'shelf_count' => 'Shelf::countItems',
    'holder_new' => 'Holder::__construct',
    'holder_take' => 'Holder::take',
    'holder_label' => 'Holder::label',
    'slow_new' => 'Slow::__construct',
    'ticks_new' => 'Ticks::__construct',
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
    'shelf_new' => [],
    'shelf_count' => [],
    'holder_new' => [],
    'holder_take' => ['c'],
    'holder_label' => ['x', 'width'],
    'slow_new' => ['ms'],
    'ticks_new' => ['n'],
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
