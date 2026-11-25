<?php
enum N: int { case One = 1; }
echo N::from("abc")->name; // refused here
