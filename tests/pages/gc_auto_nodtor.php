<?php
#[AllowDynamicProperties] class C {}
for ($i = 0; $i < 30000; $i++) { $o = new C; $o->me = $o; unset($o); }
$s = gc_status(); echo $s['runs'], " ", $s['collected'], " ", $s['threshold'], "\n";
$n = new C; echo spl_object_id($n), "\n";
