<?php
enum E: int { case A = self::B; const B = 1; }
echo E::A->value, "\n";
enum F: string { case X = 'x'; case Y = 'y'; const Z = self::X->value . self::Y->name; }
echo F::Z, "\n";
var_dump(F::tryFrom('y'), F::cases());
