<?php
trait T { function t1() {} }
enum S: string { use T; case A = 'a'; function color() {} static function first() {} }
enum U { case P; function m() {} }
print_r(get_class_methods('S')); print_r(get_class_methods(U::P));
class K { const int X = 1; const ?string Y = null; const float F = 2; const array L = [1]; }
var_dump(K::X, K::Y, K::F, K::L);
enum E: int { case A = 1; const C = self::A; const D = self::A->value; const E = self::A?->name; }
var_dump(E::C, E::D, E::E);
