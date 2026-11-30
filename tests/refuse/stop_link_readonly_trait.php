<?php
echo "before\n";
trait T {
    public readonly int $a;
    public $b;
}
readonly class C {
    use T;
}
