<?php namespace A { const K = 1; } namespace X { use const A\k; echo K, "\n"; }
