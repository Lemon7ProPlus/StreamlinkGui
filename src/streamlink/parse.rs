// src/streamlink/parse.rs

use crate::{
    core::model::{
        StreamInfo, 
        StreamMetadata, 
        StreamQuality
    }, 
    streamlink::json::StreamlinkJson
};

pub fn parse_stream_info(
    parsed: Option<StreamlinkJson>,
) -> StreamInfo {
    match parsed {
        Some(parsed) => {
            let qualities = parsed.streams.into_iter().map(|(name, stream)|{
                StreamQuality {
                    name,
                    url: stream.url.unwrap_or_default(),
                }
            }).collect::<Vec<_>>();

            let metadata = parsed.metadata.map(|m|{
                StreamMetadata {
                    id: m.id.unwrap_or_default(),
                    author: m.author.unwrap_or_default(),
                    category: m.category.unwrap_or_default(),
                    title: m.title.unwrap_or_default(),
                }
            });

            StreamInfo {
                metadata,
                qualities,
            }
        }
        None => StreamInfo { 
            metadata: None, 
            qualities: vec![], 
        }
    }
}