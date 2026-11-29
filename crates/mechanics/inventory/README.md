# Inventory

This is the inventory system of the game;


## Structure

This module contains 2 main packages, the inventory itself, that contains all the required logics. And the `_gateway` one, that contains the interfaces and components.

The `_gateway` package can be safely linked across the other modules, as it don't contain that much of items, the recompile is a kind fast.

It also don't have requirements to other local crates, that makes recompiles quick.

Avoid having links to the `inventory` crate, that should be linked only on the `core` package.

## Choices
