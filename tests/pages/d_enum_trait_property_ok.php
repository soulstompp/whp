<?php
echo "before\n";
trait T
{
    public function x() { return 1; }
}
enum E
{
    use T;
    case A;
}
echo E::A->x(), "\n";
echo "after\n";
