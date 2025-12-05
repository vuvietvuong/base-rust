use futures::StreamExt;
use rdkafka::config::ClientConfig;
use rdkafka::producer::{FutureProducer, FutureRecord};
use rdkafka::error::KafkaError;
use rdkafka::util::Timeout;
use rdkafka::consumer::{StreamConsumer, Consumer};
use rdkafka::Message;

pub async fn produce_message(brodker: &str, topic: &str, key: &str, payload: &str) -> Result<(), KafkaError> {
    let producer: FutureProducer = ClientConfig::new()
        .set("bootstrap.servers", brodker)
        .set("message.timeout.ms", "30000")
        .set("request.timeout.ms", "30000")
        .set("metadata.broker.list", brodker)
        .create()
        .expect("Producer creation error");

    let record = FutureRecord::to(topic)
        .payload(payload)
        .key(key);
    match producer.send(record, Timeout::Never).await {
        Ok(_) => {
            println!("Message sent successfully");
            Ok(())
        }
        Err((e, _)) => {
            eprintln!("Failed to send message: {}", e);
            Err(e)
        },
    }
}

pub async fn consume_message(broker: &str, group_id: &str, topic: &str) -> Result<(), KafkaError> {
    let consumer: StreamConsumer = ClientConfig::new()
        .set("group.id", group_id)
        .set("bootstrap.servers", broker)
        .set("enable.partition.eof", "false")
        .set("session.timeout.ms", "6000")
        .set("auto.offset.reset", "earliest")
        .create()?;
    consumer.subscribe(&[topic])?;

    let mut message_stream = consumer.stream();
    while let Some(message) = message_stream.next().await {
        match message {
            Ok(m) => {
                let payload = match m.payload_view::<str>() {
                    Some(Ok(s)) => s,
                    Some(Err(e)) => {
                        eprintln!("Error while deserializing message payload: {:?}", e);
                        ""
                    },
                    None => ""
                };
                println!("key: '{:?}', payload: '{}', topic: {}, partition: {}, offset: {}",
                    m.key(),
                    payload,
                    m.topic(),
                    m.partition(),
                    m.offset()
                );
            },
            Err(e) => {
                eprintln!("Error while receiving from Kafka: {:?}", e);
            }
        }
    }
    print!("End of stream");
    Ok(())
}