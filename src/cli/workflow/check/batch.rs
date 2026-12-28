use super::{check_file, record, CliError, CliReport, ConfigSession, FileReport, PreparedConfig};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

const MAX_WORKERS: usize = 4;
const FILES_PER_WORKER: usize = 8;

struct Job<'a> {
    path: &'a Path,
    config: Result<Arc<PreparedConfig>, String>,
}

fn workers(files: usize, available: usize) -> usize {
    (files / FILES_PER_WORKER)
        .min(available)
        .clamp(1, MAX_WORKERS)
}

pub(super) fn run(report: &mut CliReport, files: &[PathBuf], session: &mut ConfigSession) -> bool {
    let available = if files.len() >= FILES_PER_WORKER * 2 {
        thread::available_parallelism().map_or(1, usize::from)
    } else {
        1
    };
    let count = workers(files.len(), available);
    if count == 1 {
        return false;
    }
    let jobs: Vec<_> = files
        .iter()
        .map(|path| Job {
            path,
            config: session.load_for_path(path),
        })
        .collect();
    run_chunks(report, &jobs, count);
    true
}

fn run_chunks(report: &mut CliReport, jobs: &[Job<'_>], count: usize) {
    /* WHY: 先頭の区間を呼び出し元で処理し、完了順に依存せず入力順で結果を統合する。 */
    let cache = &crate::LintSession::default();
    thread::scope(|scope| {
        let mut chunks = jobs.chunks(jobs.len().div_ceil(count));
        let first = chunks.next().unwrap_or_default();
        let handles: Vec<_> = chunks
            .map(|chunk| {
                let handle =
                    thread::Builder::new().spawn_scoped(scope, move || check_chunk(chunk, cache));
                (chunk, handle)
            })
            .collect();
        for result in check_chunk(first, cache) {
            record(report, result);
        }
        for (chunk, handle) in handles {
            let results = finish_chunk(chunk, handle, cache);
            for result in results {
                record(report, result);
            }
        }
    });
}

type ChunkResults = Vec<Result<FileReport, CliError>>;

fn finish_chunk(
    chunk: &[Job<'_>],
    handle: std::io::Result<thread::ScopedJoinHandle<'_, ChunkResults>>,
    cache: &crate::LintSession,
) -> ChunkResults {
    match handle {
        Ok(worker) => worker
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic)),
        Err(_) => check_chunk(chunk, cache),
    }
}

fn check_chunk(jobs: &[Job<'_>], cache: &crate::LintSession) -> Vec<Result<FileReport, CliError>> {
    jobs.iter()
        .map(|job| check_file(job.path, job.config.clone(), None, Some(cache)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thread_capacity_error_falls_back_to_synchronous_checks() {
        let file = tempfile::NamedTempFile::new().unwrap();
        let job = Job {
            path: file.path(),
            config: ConfigSession::new(None).load_for_path(file.path()),
        };
        let busy = std::io::Error::from(std::io::ErrorKind::WouldBlock);
        let mut results = finish_chunk(&[job], Err(busy), &crate::LintSession::default());
        assert_eq!(results.len(), 1);
        assert_eq!(
            results.pop().unwrap().unwrap().path,
            file.path().display().to_string()
        );
    }

    #[test]
    #[should_panic(expected = "worker panic")]
    fn worker_panics_are_propagated_to_the_caller() {
        thread::scope(|scope| {
            let handle = scope.spawn(|| panic!("worker panic"));
            finish_chunk(&[], Ok(handle), &crate::LintSession::default());
        });
    }

    #[test]
    fn worker_count_is_bounded_by_work_and_available_cores() {
        assert_eq!(workers(1, 8), 1);
        assert_eq!(workers(15, 8), 1);
        assert_eq!(workers(16, 8), 2);
        assert_eq!(workers(80, 1), 1);
        assert_eq!(workers(80, 3), 3);
        assert_eq!(workers(80, 8), 4);
    }
}
