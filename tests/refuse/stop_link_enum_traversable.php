<?php
echo "before\n";
interface I extends Traversable {}
enum E implements I {
    case A;
}
