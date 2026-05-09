// src/streamlink/query.rs

use tokio::{
    process::Command,
    sync::mpsc::UnboundedSender,
};

use crate::{
    core::{
        action::Action,
        model::StreamInfo,
    },
    streamlink::{
        json::StreamlinkJson,
        parse::parse_stream_info,
    },
};

const STREAMLINK: &str = "streamlink";
const CREATE_NO_WINDOW: u32 = 0x08000000;

pub fn spawn(
    request_id: u64,
    url: String,
    tx: UnboundedSender<Action>,
){
    tokio::spawn(async move {

        let output = Command::new(STREAMLINK)
            .arg("--json")
            .arg(&url)
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .await;

        match output {

            Ok(output) => {

                let stdout =
                    String::from_utf8_lossy(
                        &output.stdout
                    );

                let parsed:
                    Result<StreamlinkJson, _>
                    = serde_json::from_str(
                        &stdout
                    );

                match parsed {

                    Ok(parsed) => {

                        let info =
                            parse_stream_info(
                                Some(parsed)
                            );

                        let _ = tx.send(
                            Action::StreamChecked {
                                request_id,
                                result: Ok(info),
                            }
                        );
                    }

                    Err(_) => {

                        let offline =
                            StreamInfo {
                                metadata: None,
                                qualities: vec![],
                            };

                        let _ = tx.send(
                            Action::StreamChecked {
                                request_id,
                                result: Ok(offline),
                            }
                        );
                    }
                }
            }

            Err(err) => {

                let _ = tx.send(
                    Action::StreamChecked {
                        request_id,
                        result: Err(
                            err.to_string()
                        ),
                    }
                );
            }
        }
    });
}