use std::{env, process::ExitCode};

mod cli;
mod process_limits;
mod service;

use cli::delivery::{self, Delivered, Format, Route, write_output};
use cli::registry;
use cli::request::{self, Request};

fn run() -> Result<(), Delivered> {
    let request = request::parse(env::args_os().skip(1))
        .map_err(|invalid| delivery::fail(invalid.route, invalid.failure))?;
    // Only a request this process answers itself prints solution digests;
    // the service ignores the variable (`value_flow::honor_digest_switch`).
    #[cfg(feature = "solution-digest")]
    if !matches!(request, Request::Service(_)) {
        typescript_parser::value_flow::honor_digest_switch();
    }
    match request {
        Request::Help(help) => cli::help::run(&help),
        Request::Version => {
            write_output(None, |writer| writer.write_all(cli::version().as_bytes()))
        }
        Request::Parse(request) => cli::parse::run(&request),
        Request::Service(request) => service_action(request),
        Request::Doctor(request) => cli::doctor::run(&request),
        Request::Query(query) => cli::query::run(query),
        Request::Edit(command) => cli::editing::run(command),
    }
}

/// A service action. Status is text, or with `--json` a document, as are
/// its failures; `--pretty` alone keeps its indented document. Stop prints
/// its verdict on stdout. Stop and serve have no document: their failures
/// are stderr's, and `--pretty` and `--output` change nothing.
fn service_action(request: request::Service) -> Result<(), Delivered> {
    let failed = |failure| delivery::fail(Route::TEXT, failure);
    match request.action {
        request::ServiceAction::Status => {
            let route = Route {
                format: request.format,
                pretty: request.pretty,
                output: request.output.as_deref(),
                new_file: false,
                operation: Some(registry::OperationId::ReferencesStatus.operation().name),
                fields: &[],
            };
            let status = match service::status(&request.project) {
                Ok(status) => status,
                Err(failure) => return Err(delivery::fail(route, failure)),
            };
            let status = &status;
            let document = request.format == Format::Json || request.pretty;
            delivery::deliver(
                route,
                Ok(delivery::Delivery {
                    code: 0,
                    document: Box::new(|writer, pretty| {
                        delivery::write_document(writer, &status.document(), pretty)
                    }),
                    text: match document {
                        true => None,
                        false => delivery::text(|| status.text(&request.project)),
                    },
                    text_is_result: true,
                }),
            )
        }
        request::ServiceAction::Stop => {
            let stopped = service::stop(&request.project).map_err(failed)?;
            write_output(None, |writer| {
                writer.write_all(stopped.text(&request.project).as_bytes())
            })
        }
        request::ServiceAction::Serve => {
            // The service's own stderr is the one place its startup cause
            // can go; a client-started service's is null, and `--doctor`
            // names the foreground run that shows it.
            if let Some(typescript_parser::allocator::HugePages::Failed { step, error }) =
                typescript_parser::allocator::huge_pages()
            {
                eprintln!("tsparse: this service runs on small pages: cannot {step}: {error}");
            }
            let environment = process_limits::Environment::read().map_err(failed)?;
            service::serve(&request.project, &environment).map_err(failed)
        }
    }
}

fn main() -> ExitCode {
    // Before the heap grows: allow transparent huge pages for this process
    // (`allocator::start`).
    typescript_parser::allocator::start();
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(delivered) => ExitCode::from(delivered.code()),
    }
}
