<?php
enum E { case A; }
$e = E::A;
$e->name = 'B'; // refused here
