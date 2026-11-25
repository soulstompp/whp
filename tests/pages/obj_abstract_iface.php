<?php
abstract class AB { abstract function f(); abstract protected function g($x); function h() { return $this->f() . $this->g(1); } }
class AC extends AB { function f() { return "f"; } public function g($x, $y = 2) { return $x + $y; } }
interface I1 { const C = 1; function a(); } interface I2 extends I1 { function b(); } interface I3 { function c(); }
class IC implements I2, I3 { function a() { return "a"; } function b() { return "b"; } function c() { return "c" . self::C . static::C . I1::C; } }
echo "1: "; echo (new AC)->h(), (new AC)->g(5), "\n";
echo "2: "; try { new AB; } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "3: "; $o = new IC; echo $o->a(), $o->b(), $o->c(), "\n";
echo "4: "; echo $o instanceof I1 ? "y" : "n", $o instanceof I3 ? "y" : "n", "\n";
echo "5: "; echo implode(",", class_implements($o)), "|", implode(",", array_keys(class_implements('IC'))), "\n";
echo "6: "; try { new I1; } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo "7: "; abstract class AD implements I1 {} class AE extends AD { function a() { return "ae"; } } echo (new AE)->a(), "\n";
// 8: in obj_abstract_iface_later.php
echo "9: "; echo IC::C, I2::C, "\n";
// 10: in obj_abstract_iface_later.php
echo "11: "; echo interface_exists('I2') ? "y" : "n", class_exists('I2') ? "y" : "n", "\n";
echo "12: "; echo (new IC) instanceof Stringable ? "y" : "n", "\n";
echo "13: "; class TS { function __toString(): string { return "ts"; } } echo (new TS) instanceof Stringable ? "y" : "n", implode(",", class_implements('TS')), "\n";
echo "14: "; abstract class AF { function concrete() { return "concrete"; } static function sf() { return "static-on-abstract"; } } echo AF::sf(), "\n";
echo "15: "; class AG extends AF {} echo (new AG)->concrete(), "\n";
echo "16: "; abstract class AH { function __construct(public $v) {} abstract function get(); } class AI extends AH { function get() { return $this->v; } } echo (new AI(4))->get(), "\n";
echo "17: "; interface IA { function x(); } interface IB { function x(); } class IAB implements IA, IB { function x() { return "both"; } } echo (new IAB)->x(), "\n";
echo "18: "; interface IC2 { const V = 'i'; } class CC2 implements IC2 { const V = 'c'; } echo CC2::V, IC2::V, "\n";
echo "19: "; class CA implements Countable { function count(): int { return 7; } } echo count(new CA), "\n";
echo "20: "; class AA implements ArrayAccess { private $d = []; function offsetExists($o): bool { echo "[exists $o]"; return isset($this->d[$o]); } function offsetGet($o): mixed { echo "[get $o]"; return $this->d[$o] ?? null; } function offsetSet($o, $v): void { echo "[set ", var_export($o, true), "]"; if ($o === null) $this->d[] = $v; else $this->d[$o] = $v; } function offsetUnset($o): void { echo "[unset $o]"; unset($this->d[$o]); } } $aa = new AA; $aa['k'] = 1; $aa[] = 2; echo $aa['k']; var_dump(isset($aa['k']), empty($aa['k'])); unset($aa['k']); echo "\n";
// 21: in obj_abstract_iface_later.php
echo "22: "; class ITR implements Iterator { private $i = 0; function current(): mixed { echo "[cur]"; return $this->i * 10; } function key(): mixed { echo "[key]"; return $this->i; } function next(): void { echo "[next]"; $this->i++; } function rewind(): void { echo "[rew]"; $this->i = 0; } function valid(): bool { echo "[valid]"; return $this->i < 2; } } foreach (new ITR as $k => $v) echo "($k=$v)"; echo "\n";
echo "23: "; foreach (new ITR as $v) echo "($v)"; echo "\n";
// 24: in obj_abstract_iface_later.php
// 25: in obj_abstract_iface_later.php
// 26: in obj_abstract_iface_later.php
