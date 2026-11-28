//! Bounded finite input and explicit runtime configuration activation.
//!
//! One extra inline byte detects overflow. Observed EOF precedes activation;
//! work remains a separate host operation, and reader errors end this attempt.

#![forbid(unsafe_code)]

use std::convert::Infallible;
use std::error::Error;
use std::fmt;
use std::fs::File;
use std::io::{self, Read, Write};

use rust_flight_framework::{
    Application, ApplicationId, ApplicationWorkContext, ConfigurationTable, Runtime,
    RuntimeConfigurationError,
};

const MAX_BYTES: usize = 2;
const SCHEMA_VERSION: u8 = 1;

type MissionRuntime = Runtime<Sampler, ValidationError, MAX_BYTES>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ValidationError {
    Length { actual: usize },
    Version { actual: u8 },
    Percent { actual: u8 },
}

#[derive(Debug)]
enum InputError {
    Read(io::Error),
    TooLarge { maximum: usize },
    InvalidReadCount { reported: usize, available: usize },
    Activation(RuntimeConfigurationError<ValidationError>),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Observation {
    revision: u64,
    percent: u8,
}

#[derive(Debug)]
enum WorkError {
    MissingConfiguration,
    InvalidConfiguration(ValidationError),
}

#[derive(Default)]
struct Sampler {
    last: Option<Observation>,
}

impl Application for Sampler {
    type StartError = Infallible;
    type WorkError = WorkError;
    type StopError = Infallible;
    type RestartError = Infallible;

    fn start(&mut self) -> Result<(), Self::StartError> {
        Ok(())
    }

    fn work(&mut self, context: ApplicationWorkContext<'_>) -> Result<(), Self::WorkError> {
        let configuration = context
            .configuration()
            .ok_or(WorkError::MissingConfiguration)?;
        let percent = decode(configuration.bytes()).map_err(WorkError::InvalidConfiguration)?;
        self.last = Some(Observation {
            revision: configuration.revision(),
            percent,
        });
        Ok(())
    }

    fn stop(&mut self) -> Result<(), Self::StopError> {
        Ok(())
    }

    fn restart(&mut self) -> Result<(), Self::RestartError> {
        Ok(())
    }
}

fn decode(bytes: &[u8]) -> Result<u8, ValidationError> {
    let [version, percent] = bytes else {
        return Err(ValidationError::Length {
            actual: bytes.len(),
        });
    };
    if *version != SCHEMA_VERSION {
        return Err(ValidationError::Version { actual: *version });
    }
    if *percent > 100 {
        return Err(ValidationError::Percent { actual: *percent });
    }
    Ok(*percent)
}

fn load_configuration(
    runtime: &mut MissionRuntime,
    reader: &mut (impl Read + ?Sized),
) -> Result<u64, InputError> {
    let mut candidate = [0; MAX_BYTES + 1];
    let mut used = 0;
    loop {
        // The previous turn either returned or left used <= MAX_BYTES,
        // preserving one nonempty overflow-probe byte for this read.
        let available = candidate.len() - used;
        let count = reader
            .read(&mut candidate[used..])
            .map_err(InputError::Read)?;
        if count > available {
            return Err(InputError::InvalidReadCount {
                reported: count,
                available,
            });
        }
        if count == 0 {
            return runtime
                .replace_configuration(&candidate[..used])
                .map_err(InputError::Activation);
        }
        used += count;
        if used > MAX_BYTES {
            return Err(InputError::TooLarge { maximum: MAX_BYTES });
        }
    }
}

fn mission() -> Result<(MissionRuntime, ApplicationId), Box<dyn Error>> {
    let table = ConfigurationTable::new(&[SCHEMA_VERSION, 10], |bytes| decode(bytes).map(|_| ()))?;
    let mut runtime = Runtime::with_configuration(1, table)?;
    let id = runtime.register(Sampler::default())?;
    runtime.start(id)?;
    Ok((runtime, id))
}

fn write_observation(
    writer: &mut impl Write,
    label: &str,
    runtime: &mut MissionRuntime,
    id: ApplicationId,
) -> Result<(), Box<dyn Error>> {
    runtime.work(id)?;
    let observation = runtime
        .application(id)?
        .last
        .ok_or_else(|| io::Error::other("successful work left no observation"))?;
    writeln!(
        writer,
        "{label}: revision={} percent={}",
        observation.revision, observation.percent
    )?;
    Ok(())
}

fn demonstration(writer: &mut impl Write) -> Result<(), Box<dyn Error>> {
    let (mut runtime, id) = mission()?;
    write_observation(writer, "initial", &mut runtime, id)?;
    load_configuration(&mut runtime, &mut &[1, 42][..])?;
    write_observation(writer, "accepted", &mut runtime, id)?;
    let rejection = load_configuration(&mut runtime, &mut &[1, 101][..])
        .err()
        .ok_or_else(|| io::Error::other("invalid demonstration input was accepted"))?;
    writeln!(writer, "rejected: {rejection}")?;
    write_observation(writer, "unchanged", &mut runtime, id)?;
    runtime.rollback_configuration()?;
    write_observation(writer, "rollback", &mut runtime, id)?;
    load_configuration(&mut runtime, &mut &[1, 7][..])?;
    write_observation(writer, "fresh", &mut runtime, id)?;
    runtime.stop(id)?;
    writeln!(writer, "state=Stopped")?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args_os().skip(1);
    let path = arguments.next();
    if arguments.next().is_some() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected at most one file path",
        )
        .into());
    }
    let mut output = io::stdout().lock();
    if let Some(path) = path {
        let mut input = File::open(path)?;
        let (mut runtime, id) = mission()?;
        load_configuration(&mut runtime, &mut input)?;
        write_observation(&mut output, "file", &mut runtime, id)?;
        runtime.stop(id)?;
        writeln!(output, "state=Stopped")?;
    } else {
        demonstration(&mut output)?;
    }
    Ok(())
}

impl fmt::Display for ValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length { actual } => {
                write!(
                    formatter,
                    "configuration length {actual}; expected two bytes"
                )
            }
            Self::Version { actual } => write!(formatter, "unsupported schema version {actual}"),
            Self::Percent { actual } => write!(formatter, "percent {actual} exceeds 100"),
        }
    }
}

impl Error for ValidationError {}

impl fmt::Display for InputError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(error) => write!(formatter, "configuration input read failed: {error}"),
            Self::TooLarge { maximum } => {
                write!(formatter, "configuration input exceeds {maximum} bytes")
            }
            Self::InvalidReadCount {
                reported,
                available,
            } => write!(
                formatter,
                "reader reported {reported} bytes for a {available}-byte buffer"
            ),
            Self::Activation(error) => error.fmt(formatter),
        }
    }
}

impl Error for InputError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Read(error) => Some(error),
            Self::Activation(error) => Some(error),
            _ => None,
        }
    }
}

impl fmt::Display for WorkError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingConfiguration => formatter.write_str("work configuration is absent"),
            Self::InvalidConfiguration(error) => error.fmt(formatter),
        }
    }
}

impl Error for WorkError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidConfiguration(error) => Some(error),
            Self::MissingConfiguration => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_flight_framework::{ApplicationState, ConfigurationError};

    struct ShortReader<'a> {
        remaining: &'a [u8],
        calls: usize,
    }

    struct FailingReader {
        prefix: &'static [u8],
        failure: Option<io::Error>,
        calls: usize,
    }

    #[derive(Debug)]
    struct ReaderFailure(String);

    struct OverflowReader {
        calls: usize,
        consumed: usize,
    }

    struct OverreportingReader {
        prefix_length: usize,
        calls: usize,
    }

    impl Read for ShortReader<'_> {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            assert!(!buffer.is_empty());
            self.calls += 1;
            if let Some((&head, tail)) = self.remaining.split_first() {
                buffer[0] = head;
                self.remaining = tail;
                return Ok(1);
            }
            Ok(0)
        }
    }

    impl Read for FailingReader {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            assert!(!buffer.is_empty());
            self.calls += 1;
            if !self.prefix.is_empty() {
                let length = self.prefix.len().min(buffer.len());
                buffer[..length].copy_from_slice(&self.prefix[..length]);
                self.prefix = &self.prefix[length..];
                return Ok(length);
            }
            Err(self.failure.take().expect("a read error ends the attempt"))
        }
    }

    impl fmt::Display for ReaderFailure {
        fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str(&self.0)
        }
    }

    impl Error for ReaderFailure {}

    impl Read for OverflowReader {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            assert!(!buffer.is_empty());
            self.calls += 1;
            assert!(self.calls <= 3, "overflow input must not be drained");
            buffer[0] = 1;
            self.consumed += 1;
            Ok(1)
        }
    }

    impl Read for OverreportingReader {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            assert!(!buffer.is_empty());
            self.calls += 1;
            if self.calls == 1 && self.prefix_length > 0 {
                buffer[..self.prefix_length].copy_from_slice(&[1, 42][..self.prefix_length]);
                return Ok(self.prefix_length);
            }
            Ok(usize::MAX)
        }
    }

    fn observed(runtime: &mut MissionRuntime, id: ApplicationId) -> Observation {
        runtime.work(id).unwrap();
        runtime.application(id).unwrap().last.unwrap()
    }

    fn accepted(runtime: &mut MissionRuntime) {
        assert_eq!(load_configuration(runtime, &mut &[1, 20][..]).unwrap(), 2);
    }

    fn assert_retained_lineage(mut runtime: MissionRuntime, id: ApplicationId) {
        assert_eq!(
            observed(&mut runtime, id),
            Observation {
                revision: 2,
                percent: 20,
            }
        );
        assert_eq!(runtime.rollback_configuration(), Ok(1));
        assert_eq!(observed(&mut runtime, id).percent, 10);
        assert_eq!(
            runtime.rollback_configuration(),
            Err(RuntimeConfigurationError::Table(
                ConfigurationError::NoRollbackAvailable
            ))
        );
        assert_eq!(
            load_configuration(&mut runtime, &mut &[1, 30][..]).unwrap(),
            3
        );
        assert_eq!(observed(&mut runtime, id).percent, 30);
        assert_eq!(runtime.state(id), Ok(ApplicationState::Running));
    }

    #[test]
    fn short_reads_require_eof_and_activation_waits_for_explicit_work() {
        let (mut runtime, id) = mission().unwrap();
        let original = observed(&mut runtime, id);
        let mut reader = ShortReader {
            remaining: &[1, 42],
            calls: 0,
        };
        assert_eq!(load_configuration(&mut runtime, &mut reader).unwrap(), 2);
        assert_eq!(reader.calls, 3);
        assert!(reader.remaining.is_empty());
        assert_eq!(runtime.application(id).unwrap().last, Some(original));
        assert_eq!(
            observed(&mut runtime, id),
            Observation {
                revision: 2,
                percent: 42,
            }
        );
    }

    #[test]
    fn malformed_inputs_preserve_active_rollback_and_revision_lineage() {
        for bytes in [
            &[][..],
            &[1][..],
            &[2, 7][..],
            &[1, 101][..],
            &[1, 7, 9][..],
        ] {
            let (mut runtime, id) = mission().unwrap();
            accepted(&mut runtime);
            let error = load_configuration(&mut runtime, &mut &bytes[..]).unwrap_err();
            match bytes {
                [] | [_] => assert!(matches!(
                    error,
                    InputError::Activation(RuntimeConfigurationError::Table(
                        ConfigurationError::Rejected(ValidationError::Length { actual })
                    )) if actual == bytes.len()
                )),
                [2, _] => assert!(matches!(
                    error,
                    InputError::Activation(RuntimeConfigurationError::Table(
                        ConfigurationError::Rejected(ValidationError::Version { actual: 2 })
                    ))
                )),
                [1, 101] => assert!(matches!(
                    error,
                    InputError::Activation(RuntimeConfigurationError::Table(
                        ConfigurationError::Rejected(ValidationError::Percent { actual: 101 })
                    ))
                )),
                _ => assert!(matches!(error, InputError::TooLarge { maximum: 2 })),
            }
            assert_retained_lineage(runtime, id);
        }
    }

    #[test]
    fn io_errors_preserve_the_owned_source_and_abandon_valid_prefixes() {
        for prefix in [&[][..], &[1][..], &[1, 42][..]] {
            let (mut runtime, id) = mission().unwrap();
            accepted(&mut runtime);
            let marker = Box::new(ReaderFailure(format!("prefix length {}", prefix.len())));
            let marker_address = &*marker as *const ReaderFailure;
            let marker: Box<dyn Error + Send + Sync> = marker;
            let mut reader = FailingReader {
                prefix,
                failure: Some(io::Error::other(marker)),
                calls: 0,
            };
            let error = load_configuration(&mut runtime, &mut reader).unwrap_err();
            let original = error.source().unwrap().downcast_ref::<io::Error>().unwrap();
            assert_eq!(original.kind(), io::ErrorKind::Other);
            let retained = original
                .get_ref()
                .unwrap()
                .downcast_ref::<ReaderFailure>()
                .unwrap();
            assert_eq!(retained as *const ReaderFailure, marker_address);
            assert_eq!(retained.0, format!("prefix length {}", prefix.len()));
            assert_eq!(reader.calls, if prefix.is_empty() { 1 } else { 2 });
            assert_retained_lineage(runtime, id);
        }
    }

    #[test]
    fn interrupted_read_is_returned_without_hidden_retry_or_activation() {
        for kind in [io::ErrorKind::Interrupted, io::ErrorKind::WouldBlock] {
            let (mut runtime, id) = mission().unwrap();
            accepted(&mut runtime);
            let mut reader = FailingReader {
                prefix: &[1, 42],
                failure: Some(io::Error::new(kind, "source unavailable")),
                calls: 0,
            };
            let error = load_configuration(&mut runtime, &mut reader).unwrap_err();
            assert!(matches!(error, InputError::Read(ref source) if source.kind() == kind));
            assert_eq!(reader.calls, 2);
            assert_retained_lineage(runtime, id);
        }
    }

    #[test]
    fn overflow_stops_after_the_probe_without_draining_the_source() {
        let (mut runtime, id) = mission().unwrap();
        accepted(&mut runtime);
        let mut reader = OverflowReader {
            calls: 0,
            consumed: 0,
        };
        let error = load_configuration(&mut runtime, &mut reader).unwrap_err();
        assert!(matches!(error, InputError::TooLarge { maximum: 2 }));
        assert!(error.source().is_none());
        assert_eq!((reader.calls, reader.consumed), (3, 3));
        assert_retained_lineage(runtime, id);
    }

    #[test]
    fn impossible_read_counts_are_rejected_before_arithmetic_or_indexing() {
        for prefix_length in 0..=MAX_BYTES {
            let (mut runtime, id) = mission().unwrap();
            accepted(&mut runtime);
            let mut reader = OverreportingReader {
                prefix_length,
                calls: 0,
            };
            let error = load_configuration(&mut runtime, &mut reader).unwrap_err();
            assert!(matches!(
                error,
                InputError::InvalidReadCount { reported: usize::MAX, available }
                    if available == MAX_BYTES + 1 - prefix_length
            ));
            assert!(error.source().is_none());
            assert_eq!(reader.calls, if prefix_length == 0 { 1 } else { 2 });
            assert_retained_lineage(runtime, id);
        }
    }

    #[test]
    fn validation_source_chain_and_error_precedence_are_preserved() {
        let (mut runtime, id) = mission().unwrap();
        let error = load_configuration(&mut runtime, &mut &[2, 101][..]).unwrap_err();
        let runtime_error = error
            .source()
            .unwrap()
            .downcast_ref::<RuntimeConfigurationError<ValidationError>>()
            .unwrap();
        let configuration_error = runtime_error
            .source()
            .unwrap()
            .downcast_ref::<ConfigurationError<ValidationError>>()
            .unwrap();
        assert_eq!(
            configuration_error.source().unwrap().downcast_ref(),
            Some(&ValidationError::Version { actual: 2 })
        );
        assert_eq!(observed(&mut runtime, id).revision, 1);
        assert_eq!(
            load_configuration(&mut runtime, &mut &[1, 0][..]).unwrap(),
            2
        );
        assert_eq!(observed(&mut runtime, id).percent, 0);
        assert_eq!(
            load_configuration(&mut runtime, &mut &[1, 100][..]).unwrap(),
            3
        );
        assert_eq!(observed(&mut runtime, id).percent, 100);
    }

    #[test]
    fn demonstration_stdout_records_acceptance_rejection_rollback_and_shutdown() {
        let mut output = Vec::new();
        demonstration(&mut output).unwrap();
        assert_eq!(
            String::from_utf8(output).unwrap(),
            concat!(
                "initial: revision=1 percent=10\n",
                "accepted: revision=2 percent=42\n",
                "rejected: configuration validation rejected: percent 101 exceeds 100\n",
                "unchanged: revision=2 percent=42\n",
                "rollback: revision=1 percent=10\n",
                "fresh: revision=3 percent=7\n",
                "state=Stopped\n",
            )
        );
    }
}
