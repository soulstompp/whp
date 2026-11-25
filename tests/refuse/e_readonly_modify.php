<?php
class P { public function __construct(public readonly int $x) {} }
$p = new P(1);
$p->x = 2; // refused here
