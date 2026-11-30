<?php
namespace A { class C {} }
namespace Y { class C {} }
namespace X { use A\C; echo "1: ", C::class, " (Y\\C elsewhere does not conflict)\n"; }
namespace X { class C {} echo "2: ", C::class, " (X\\C declared in a later block after a use A\\C in an earlier one)\n"; }
