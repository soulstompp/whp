<?php
namespace A\B;
class C { public $p = 1; protected $q = 2; private $r = 3; }
enum E: int { case X = 1; }
enum U { case Y; }
function f() {}
echo "1:\n"; var_dump(new C);
echo "2:\n"; print_r(new C); echo "\n";
echo "3:\n"; var_export(new C); echo "\n";
echo "5:\n"; var_dump(E::X, U::Y);
echo "6:\n"; var_export(E::X); echo "\n"; var_export([U::Y]); echo "\n";
echo "7: ", print_r(E::X, true), "\n";
echo "13:\n"; var_dump((array) new C);
echo "19:\n"; var_dump([C::class => 1]);
