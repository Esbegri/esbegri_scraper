# Esbegri Async Scraper & Data Pipeline

A high-performance, asynchronous web scraper and data processing pipeline built with Rust. This tool concurrently fetches data from target structures using an event-driven channel architecture and safely persists the records into a SQLite database.

## Architecture & Features

- **Concurrent Scraping:** Utilizes `tokio::spawn` to dispatch asynchronous tasks for multiple URLs simultaneously, optimizing network I/O boundaries.
- **Thread-Safe Pipeline:** Implements a Multi-Producer, Single-Consumer (`tokio::sync::mpsc`) channel to stream crawled items safely across threads without state mutation conflicts.
- **Persistent Storage:** Leverages `rusqlite` on the main consumer thread to bundle records efficiently into an embedded SQLite instance (`products.db`).
- **Memory Optimization:** Isolates non-`Send` DOM reference Lifetimes (`scraper::ElementRef`) inside dedicated inner scopes to satisfy strict thread-safety boundaries.

## Prerequisites

- Rust (Stable Channel - 2021/2024 Edition)
- Cargo Package Manager

## Installation & Run

1. Clone the repository:
```bash
git clone [https://github.com/Esbegri/esbegri_scraper.git](https://github.com/Esbegri/esbegri_scraper.git)
cd esbegri_scraper