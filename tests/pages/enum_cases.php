<?php
interface HasColor { function color(); }
trait Named { function label() { return strtolower($this->name); } static function count() { return count(self::cases()); } }
enum N: int { case One = 1; case Two = 2; case Three = 3; const X = self::Two; const Y = 5; }
enum S: string implements HasColor { use Named; case A = 'a' . 'x'; case B = 'b'; function color() { return $this->name . static::class . self::class; } static function first() { return self::cases()[0]; } }
enum U { case P; case Q; case R; public function isP() { return $this === self::P; } }
$o = new stdClass;
echo spl_object_id(N::Three), spl_object_id(N::One), "\n";
echo spl_object_id(new stdClass), "\n";
$c = N::cases(); echo spl_object_id($c[1]), "\n";
echo spl_object_id(S::from('b')), spl_object_id(S::A), "\n";
echo spl_object_id(U::Q), "\n"; var_dump(U::cases()); echo spl_object_id(U::R), spl_object_id(U::P), "\n";
echo S::A->color(), S::first()->name, S::B->label(), S::count(), "\n"; var_dump(S::A instanceof HasColor, S::A->value);
var_dump(N::One <=> N::Two, N::One <=> N::One, U::P == U::Q, U::P != U::Q, U::P <=> 1, N::One == "1", U::P == true, U::P == null, null == U::P, U::P < U::Q, U::P > U::Q, N::One < 2, N::One == 1, U::P == [], U::P == $o);
var_dump(get_object_vars(N::One), property_exists(N::One, 'value'), property_exists(U::P, 'value'));
foreach (N::Two as $k => $v) echo "$k=$v "; echo "\n";
var_dump(N::from("2"), N::tryFrom("3"), N::tryFrom(7), S::tryFrom('zz'), N::from(true), N::tryFrom(" 2"), N::from(3.0), S::from('ax'));
var_dump(N::X, N::X === N::Two, N::Y, U::P->isP(), U::Q->isP());
var_dump(U::P->name, isset(U::P->value), U::P?->name);
$e = U::P; var_dump($e);
var_export([U::P, N::One, 'k' => [S::B]]); echo "\n";
print_r([U::P, N::One, S::B]); echo "\n";
$h = new stdClass; $h->e = N::Two; $h->list = [U::Q]; var_dump($h); print_r($h); echo "\n"; var_export($h); echo "\n";
var_dump((bool) U::P, gettype(U::P), U::P instanceof UnitEnum, U::P instanceof BackedEnum, N::One instanceof BackedEnum);
var_dump(class_exists('U'), enum_exists('U'), enum_exists('stdClass'), enum_exists('Nope'));
echo get_class(U::P), get_parent_class(U::P) === false ? 'nop' : 'p', "\n";
print_r(class_implements('S')); print_r(class_implements(U::P));
$arr = [N::One, N::Two]; var_dump(in_array(N::Two, $arr), array_search(N::Two, $arr, true), in_array(N::Three, $arr), in_array(N::Three, $arr, true));
var_dump(U::P === U::P, (array) U::Q, (array) S::B);
echo match(N::from(2)) { N::One => "one", N::Two => "two", default => "x" }, "\n";
function f($n) { return $n->value; }
echo f(N::One), f(N::Three), "\n";
$k = 'Three'; echo constant("N::$k")->value, constant('U::Q')->name, "\n";
var_dump(N::One == N::from(1));
enum E2: string { case X = 'x'; const ALL = [self::X]; }
var_dump(E2::ALL, E2::ALL[0] === E2::X);
