<?php
// json_encode() of objects: their public properties, enums' cases, and the JsonSerializable ones
// whose jsonSerialize() is called as the encoding reaches each.
class Point {
    public $x = 1;
    protected $y = 2;
    private $z = 3;
    public ?int $unset;
    public array $list = [1, 2];
    public $nested;
    public function encoded() {
        return json_encode($this);
    }
}
class Child extends Point {
    public $more = 'child';
}
$p = new Point;
$p->nested = new stdClass;
echo json_encode($p), "\n", $p->encoded(), "\n", json_encode(new Child), "\n";
echo json_encode(new stdClass), ' ', json_encode([new stdClass]), ' ', json_encode([[], new stdClass], JSON_PRETTY_PRINT), "\n";
echo json_encode((object)['a' => 1, '0' => 2, '' => 3, 'b' => [1, 'x' => 2]]), "\n";
echo json_encode((object)[], JSON_FORCE_OBJECT), ' ', json_encode([(object)['k' => 1.0]], JSON_PRESERVE_ZERO_FRACTION), "\n";
echo json_encode(new Point, JSON_PRETTY_PRINT), "\n";
enum Suit: string {
    case Hearts = 'H';
    case Spades = 'S';
}
enum Rank: int {
    case Ace = 1;
}
enum Plain {
    case One;
}
echo json_encode([Suit::Hearts, Rank::Ace, 'k' => Suit::Spades]), "\n";
var_dump(json_encode(Plain::One), json_last_error(), json_last_error_msg());
var_dump(json_encode([Plain::One, 1], JSON_PARTIAL_OUTPUT_ON_ERROR), json_last_error());
class Loop {
    public $self;
}
$l = new Loop;
$l->self = $l;
var_dump(json_encode($l), json_last_error_msg());
var_dump(json_encode([$l], JSON_PARTIAL_OUTPUT_ON_ERROR), json_last_error_msg());
$shared = new stdClass;
$shared->v = 1;
echo json_encode([$shared, $shared, 'again' => [$shared]]), "\n";
// JsonSerializable: called at PHP's moment, its answer encoded in the object's place.
class Shown implements JsonSerializable {
    public function __construct(public $name, public $value) {}
    public function jsonSerialize(): mixed {
        echo "[", $this->name, "]";
        return $this->value;
    }
}
echo json_encode([new Shown('a', [new Shown('b', 'two'), new Shown('c', 3)]), new Shown('d', 4)]), "\n";
echo json_encode(new Shown('e', new Shown('f', ['x' => new Shown('g', null)]))), "\n";
echo json_encode(['k' => new Shown('h', (object)['p' => new Shown('i', 1.5)])], JSON_PRETTY_PRINT), "\n";
$k = new Shown('k', 0);
$k->value = new Shown('m', $k);
var_dump(json_encode($k), json_last_error_msg());
$n = new Shown('n', null);
$n->value = [$n];
var_dump(json_encode($n), json_last_error_msg());
var_dump(json_encode(new Shown('inf', INF)), json_last_error_msg());
var_dump(json_encode([INF, new Shown('after', 1)]), json_last_error_msg());
var_dump(json_encode([INF, new Shown('partial', 1)], JSON_PARTIAL_OUTPUT_ON_ERROR), json_last_error_msg());
var_dump(json_encode([[[new Shown('deep', [[1]])]]], 0, 2), json_last_error_msg());
var_dump(json_encode([new Shown('shallow', [[1]])], 0, 1), json_last_error_msg());
$s = new Shown('same', 5);
echo json_encode([$s, $s, $s]), "\n";
echo json_encode(new Shown('obj', new Point)), "\n";
echo json_encode(new Shown('suit', Suit::Spades)), "\n";
var_dump(json_encode(new Shown('plain', Plain::One)), json_last_error());
echo json_encode(new Shown('outer', json_encode(new Shown('inner', 'x')))), "\n";
try {
    json_encode([new Shown('t', INF)], JSON_THROW_ON_ERROR);
} catch (JsonException $e) {
    echo "\n", get_class($e), ': ', $e->getMessage(), ' ', $e->getCode(), "\n";
}
var_dump(new Shown('i', 1) instanceof JsonSerializable, class_implements(new Shown('j', 1)));
// A throw out of jsonSerialize(): its trace holds json_encode's call.
class Throws implements JsonSerializable {
    public function jsonSerialize(): mixed {
        throw new RuntimeException('not now');
    }
}
function encode($v, $flags = 0) {
    return json_encode($v, $flags);
}
try {
    encode(['a' => 1, 'b' => new Throws], JSON_PRETTY_PRINT);
} catch (RuntimeException $e) {
    echo get_class($e), ': ', $e->getMessage(), ' ', $e->getLine(), "\n", $e->getTraceAsString(), "\n";
    var_dump(count($e->getTrace()), $e->getTrace()[1]['function'], $e->getTrace()[0]['function']);
}
var_dump(json_last_error());
echo "done\n";
// A jsonSerialize() that answers with its own object: written by its properties.
class Me implements JsonSerializable {
    public $a = 1;
    public $v;
    public function __construct(public $n) {}
    public function jsonSerialize(): mixed { echo "[{$this->n}]"; return $this->v ?? $this; }
}
var_dump(json_encode(new Me(1)));
$j = new Me(2); $j->v = null; $k = new Me(3); $k->v = null;
class Self2 implements JsonSerializable {
    public $o;
    public function __construct(public $n) {}
    public function jsonSerialize(): mixed { echo "[{$this->n}]"; return $this; }
}
$s = new Self2('s'); $s->o = $s;
var_dump(json_encode($s), json_last_error_msg());
$t = new Self2('t'); $u = new Self2('u'); $t->o = $u; $u->o = $t;
var_dump(json_encode($t), json_last_error_msg());
$w = new Self2('w'); $w->o = [new Self2('x'), (object)['back' => $w]];
var_dump(json_encode($w), json_last_error_msg());
$m = new Me('m'); $m->v = [$m];
var_dump(json_encode($m), json_last_error_msg());
$p = new stdClass; $q = new Me('q'); $q->v = $p; $p->q = $q;
var_dump(json_encode($p), json_last_error_msg());
var_dump(json_encode([$p, $q], JSON_PARTIAL_OUTPUT_ON_ERROR), json_last_error_msg());
